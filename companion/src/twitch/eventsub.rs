use std::io;
use std::net::{TcpStream, ToSocketAddrs};
use std::sync::Arc;
use std::thread;
use std::time::Duration;

use serde::Deserialize;
use serde_json::{Value, json};
use tungstenite::client::IntoClientRequest;
use tungstenite::http::Uri;
use tungstenite::stream::MaybeTlsStream;
use tungstenite::{HandshakeError, Message, WebSocket};

use super::account::{Credentials, TwitchAccount};
use super::alerts::{add_avatar, alert_from_event, goal_event, strip_cheermotes};
use super::helix::HelixClient;
use crate::events::EventBroadcaster;

// Constants
pub const EVENTSUB_URL: &str = "wss://eventsub.wss.twitch.tv/ws";
const SUBSCRIPTIONS_PATH: &str = "/eventsub/subscriptions";
const WELCOME_TIMEOUT: Duration = Duration::from_secs(15);
const CONNECT_TIMEOUT: Duration = Duration::from_secs(10);
#[cfg(not(test))]
const HANDSHAKE_TIMEOUT: Duration = Duration::from_secs(10);
#[cfg(test)]
const HANDSHAKE_TIMEOUT: Duration = Duration::from_secs(1);
const RECONNECT_HOST_SUFFIX: &str = ".twitch.tv";
const KEEPALIVE_GRACE: Duration = Duration::from_secs(10);
const LOGGED_OUT_POLL_INTERVAL: Duration = Duration::from_secs(10);
const MAX_RETRY_DELAY_SECONDS: u64 = 120;

// Types
type Socket = WebSocket<MaybeTlsStream<TcpStream>>;

#[derive(Debug, Clone, PartialEq)]
pub enum EventSubMessage {
    Welcome {
        session_id: String,
        keepalive_timeout: Duration,
    },
    Keepalive,
    Notification {
        subscription_type: String,
        event: Value,
    },
    Reconnect {
        url: String,
    },
    Revocation {
        subscription_type: String,
        status: String,
    },
    Other,
}

#[derive(Deserialize)]
struct Envelope {
    metadata: Metadata,
    #[serde(default)]
    payload: Value,
}

#[derive(Deserialize)]
struct Metadata {
    message_type: String,
}

pub struct EventSubClient {
    account: Arc<TwitchAccount>,
    helix: Arc<HelixClient>,
    events: Arc<EventBroadcaster>,
    url: String,
    is_allowed_reconnect: fn(&str) -> bool,
}

// Parsing
pub fn parse_message(text: &str) -> Result<EventSubMessage, String> {
    let envelope: Envelope = serde_json::from_str(text).map_err(|error| error.to_string())?;
    let payload = &envelope.payload;
    let text_at = |value: &Value| value.as_str().map(str::to_owned);
    Ok(match envelope.metadata.message_type.as_str() {
        "session_welcome" => EventSubMessage::Welcome {
            session_id: text_at(&payload["session"]["id"])
                .ok_or_else(|| "welcome message without session id".to_owned())?,
            keepalive_timeout: Duration::from_secs(
                payload["session"]["keepalive_timeout_seconds"]
                    .as_u64()
                    .unwrap_or(10),
            ),
        },
        "session_keepalive" => EventSubMessage::Keepalive,
        "notification" => EventSubMessage::Notification {
            subscription_type: text_at(&payload["subscription"]["type"]).unwrap_or_default(),
            event: payload["event"].clone(),
        },
        "session_reconnect" => EventSubMessage::Reconnect {
            url: text_at(&payload["session"]["reconnect_url"])
                .ok_or_else(|| "reconnect message without URL".to_owned())?,
        },
        "revocation" => EventSubMessage::Revocation {
            subscription_type: text_at(&payload["subscription"]["type"]).unwrap_or_default(),
            status: text_at(&payload["subscription"]["status"]).unwrap_or_default(),
        },
        _ => EventSubMessage::Other,
    })
}

fn subscriptions(session_id: &str, user_id: &str) -> Vec<(&'static str, String)> {
    let broadcaster = json!({ "broadcaster_user_id": user_id });
    [
        (
            "channel.follow",
            "2",
            json!({ "broadcaster_user_id": user_id, "moderator_user_id": user_id }),
        ),
        (
            "channel.chat.notification",
            "1",
            json!({ "broadcaster_user_id": user_id, "user_id": user_id }),
        ),
        ("channel.cheer", "1", broadcaster.clone()),
        ("channel.goal.begin", "1", broadcaster.clone()),
        ("channel.goal.progress", "1", broadcaster.clone()),
        ("channel.goal.end", "1", broadcaster),
        (
            "channel.raid",
            "1",
            json!({ "to_broadcaster_user_id": user_id }),
        ),
    ]
    .into_iter()
    .map(|(kind, version, condition)| {
        let body = json!({
            "type": kind,
            "version": version,
            "condition": condition,
            "transport": { "method": "websocket", "session_id": session_id },
        });
        (kind, body.to_string())
    })
    .collect()
}

// Client
impl EventSubClient {
    pub fn new(
        account: Arc<TwitchAccount>,
        helix: Arc<HelixClient>,
        events: Arc<EventBroadcaster>,
        url: &str,
    ) -> Self {
        Self {
            account,
            helix,
            events,
            url: url.to_owned(),
            is_allowed_reconnect: is_twitch_reconnect_url,
        }
    }

    pub fn start(self) {
        thread::spawn(move || self.run());
    }

    fn run(&self) {
        let mut failures = 0;
        loop {
            let Some(credentials) = self.account.credentials() else {
                thread::sleep(LOGGED_OUT_POLL_INTERVAL);
                continue;
            };
            match self.run_session(&credentials, &mut failures) {
                Ok(()) => failures = 0,
                Err(error) => {
                    eprintln!("EventSub: {error}");
                    failures += 1;
                    thread::sleep(Duration::from_secs(
                        2_u64.saturating_pow(failures).min(MAX_RETRY_DELAY_SECONDS),
                    ));
                }
            }
        }
    }

    // Resets the failure count once the session is subscribed, so a session that ran
    // and later dropped reconnects quickly. Ends without error after a logout or a new
    // login, so the next session subscribes again with the new token.
    fn run_session(&self, login: &Credentials, failures: &mut u32) -> Result<(), String> {
        let mut socket = connect(&self.url)?;
        let mut is_subscribed = false;
        loop {
            let Some(text) = read_text(&mut socket)? else {
                continue;
            };
            match parse_message(&text)? {
                EventSubMessage::Welcome {
                    session_id,
                    keepalive_timeout,
                } => {
                    set_read_timeout(&socket, keepalive_timeout + KEEPALIVE_GRACE)?;
                    if !is_subscribed {
                        self.subscribe(&session_id, &login.user_id)?;
                        is_subscribed = true;
                        *failures = 0;
                    }
                }
                EventSubMessage::Notification {
                    subscription_type,
                    event,
                } => self.handle_notification(&subscription_type, &event),
                EventSubMessage::Reconnect { url } => {
                    if !(self.is_allowed_reconnect)(&url) {
                        return Err(format!(
                            "Twitch asked to reconnect to an unexpected address: {url}"
                        ));
                    }
                    let next = connect_and_wait_for_welcome(&url)?;
                    let _ = socket.close(None);
                    socket = next;
                }
                EventSubMessage::Revocation {
                    subscription_type,
                    status,
                } => {
                    return Err(format!(
                        "Twitch revoked the {subscription_type} subscription ({status})"
                    ));
                }
                EventSubMessage::Keepalive | EventSubMessage::Other => {}
            }
            if !self.is_current_login(login) {
                let _ = socket.close(None);
                return Ok(());
            }
        }
    }

    fn is_current_login(&self, login: &Credentials) -> bool {
        self.account.credentials().is_some_and(|current| {
            current.user_id == login.user_id && current.login_generation == login.login_generation
        })
    }

    fn subscribe(&self, session_id: &str, user_id: &str) -> Result<(), String> {
        let all = subscriptions(session_id, user_id);
        let total = all.len();
        let failures: Vec<String> = all
            .into_iter()
            .filter_map(
                |(kind, body)| match self.helix.post(SUBSCRIPTIONS_PATH, &body) {
                    Ok(response) if response.status == 202 => None,
                    Ok(response) if response.status == 403 => Some(format!(
                        "{kind}: the login lacks the permission; please log in again"
                    )),
                    Ok(response) => Some(format!(
                        "{kind}: HTTP {} {}",
                        response.status, response.body
                    )),
                    Err(error) => Some(format!("{kind}: {error}")),
                },
            )
            .collect();
        if failures.len() == total {
            return Err(format!(
                "creating the subscriptions failed: {}",
                failures.join("; ")
            ));
        }
        for failure in failures {
            eprintln!("EventSub subscription failed: {failure}");
        }
        Ok(())
    }

    fn handle_notification(&self, subscription_type: &str, event: &Value) {
        if let Some(goal_event) = goal_event(subscription_type, event) {
            self.events.publish("twitch-goal", &goal_event);
            return;
        }
        let Some(mut alert) = alert_from_event(subscription_type, event) else {
            return;
        };
        let user = alert["userId"]
            .as_str()
            .filter(|user_id| !user_id.is_empty())
            .and_then(|user_id| self.helix.user(user_id).ok());
        add_avatar(&mut alert, user.as_ref());
        if alert["type"] == "cheer"
            && let Some(broadcaster_id) = event["broadcaster_user_id"].as_str()
            && let Ok(prefixes) = self.helix.cheermote_prefixes(broadcaster_id)
        {
            let message =
                strip_cheermotes(alert["message"].as_str().unwrap_or_default(), &prefixes);
            alert["message"] = json!(message);
        }
        self.events.publish("alert", &alert);
    }
}

// Socket helpers
fn is_twitch_reconnect_url(url: &str) -> bool {
    url.parse::<Uri>().is_ok_and(|uri| {
        uri.scheme_str() == Some("wss")
            && uri
                .host()
                .is_some_and(|host| host.to_ascii_lowercase().ends_with(RECONNECT_HOST_SUFFIX))
    })
}

// tungstenite::connect has no timeouts, so a stalled TCP connect, TLS or WebSocket
// handshake would block the EventSub thread for good.
fn connect(url: &str) -> Result<Socket, String> {
    let failed = |error: &dyn std::fmt::Display| format!("connecting to {url} failed: {error}");
    let request = url.into_client_request().map_err(|error| failed(&error))?;
    let stream = open_stream(request.uri()).map_err(|error| failed(&error))?;
    let (socket, _) = tungstenite::client_tls(request, stream).map_err(|error| match error {
        HandshakeError::Failure(error) => failed(&error),
        HandshakeError::Interrupted(_) => failed(&"the handshake timed out"),
    })?;
    set_read_timeout(&socket, WELCOME_TIMEOUT)?;
    Ok(socket)
}

fn open_stream(uri: &Uri) -> io::Result<TcpStream> {
    let host = uri
        .host()
        .ok_or_else(|| io::Error::new(io::ErrorKind::InvalidInput, "the URL has no host"))?;
    let host = host.trim_start_matches('[').trim_end_matches(']');
    let default_port = if uri.scheme_str() == Some("wss") {
        443
    } else {
        80
    };
    let port = uri.port_u16().unwrap_or(default_port);
    let mut last_error = io::Error::new(io::ErrorKind::NotFound, "no address found");
    for address in (host, port).to_socket_addrs()? {
        match TcpStream::connect_timeout(&address, CONNECT_TIMEOUT) {
            Ok(stream) => {
                stream.set_nodelay(true)?;
                stream.set_read_timeout(Some(HANDSHAKE_TIMEOUT))?;
                stream.set_write_timeout(Some(HANDSHAKE_TIMEOUT))?;
                return Ok(stream);
            }
            Err(error) => last_error = error,
        }
    }
    Err(last_error)
}

fn connect_and_wait_for_welcome(url: &str) -> Result<Socket, String> {
    let mut socket = connect(url)?;
    loop {
        if let Some(text) = read_text(&mut socket)?
            && let EventSubMessage::Welcome {
                keepalive_timeout, ..
            } = parse_message(&text)?
        {
            set_read_timeout(&socket, keepalive_timeout + KEEPALIVE_GRACE)?;
            return Ok(socket);
        }
    }
}

fn read_text(socket: &mut Socket) -> Result<Option<String>, String> {
    match socket.read() {
        Ok(Message::Text(text)) => Ok(Some(text.to_string())),
        Ok(Message::Close(_)) => Err("Twitch closed the connection".to_owned()),
        Ok(_) => {
            let _ = socket.flush();
            Ok(None)
        }
        Err(error) => Err(format!("connection lost: {error}")),
    }
}

fn set_read_timeout(socket: &Socket, timeout: Duration) -> Result<(), String> {
    let stream = match socket.get_ref() {
        MaybeTlsStream::Plain(stream) => stream,
        MaybeTlsStream::Rustls(stream) => &stream.sock,
        _ => return Ok(()),
    };
    stream
        .set_read_timeout(Some(timeout))
        .map_err(|error| error.to_string())
}

// Tests
#[cfg(test)]
mod tests {
    use std::net::TcpListener;
    use std::time::{Duration, Instant};

    use super::*;
    use crate::twitch::test_support::account_fixture;

    fn welcome(session_id: &str) -> String {
        json!({
            "metadata": { "message_type": "session_welcome" },
            "payload": { "session": { "id": session_id, "keepalive_timeout_seconds": 10 } },
        })
        .to_string()
    }

    fn follow(name: &str) -> String {
        json!({
            "metadata": { "message_type": "notification", "subscription_type": "channel.follow" },
            "payload": {
                "subscription": { "type": "channel.follow" },
                "event": { "user_id": "7", "user_login": name.to_lowercase(), "user_name": name, "broadcaster_user_id": "42" },
            },
        })
        .to_string()
    }

    fn fake_server(messages: Vec<String>) -> (String, thread::JoinHandle<()>) {
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let url = format!("ws://{}", listener.local_addr().unwrap());
        let handle = thread::spawn(move || {
            let (stream, _) = listener.accept().unwrap();
            let mut socket = tungstenite::accept(stream).unwrap();
            for message in messages {
                socket.send(Message::text(message)).unwrap();
            }
            thread::sleep(Duration::from_millis(300));
        });
        (url, handle)
    }

    fn keepalive_server() -> (String, thread::JoinHandle<()>) {
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let url = format!("ws://{}", listener.local_addr().unwrap());
        let handle = thread::spawn(move || {
            let (stream, _) = listener.accept().unwrap();
            let mut socket = tungstenite::accept(stream).unwrap();
            socket.send(Message::text(welcome("session"))).unwrap();
            let keepalive = json!({
                "metadata": { "message_type": "session_keepalive" },
                "payload": {},
            })
            .to_string();
            let deadline = Instant::now() + Duration::from_secs(10);
            while Instant::now() < deadline && socket.send(Message::text(keepalive.clone())).is_ok()
            {
                thread::sleep(Duration::from_millis(20));
            }
        });
        (url, handle)
    }

    fn wait_until(condition: impl Fn() -> bool) {
        let deadline = Instant::now() + Duration::from_secs(5);
        while !condition() {
            assert!(Instant::now() < deadline, "the condition was never met");
            thread::sleep(Duration::from_millis(5));
        }
    }

    #[test]
    fn parses_eventsub_messages() {
        assert_eq!(
            parse_message(&welcome("abc")).unwrap(),
            EventSubMessage::Welcome {
                session_id: "abc".to_owned(),
                keepalive_timeout: Duration::from_secs(10)
            }
        );
        assert_eq!(
            parse_message(r#"{"metadata":{"message_type":"session_keepalive"},"payload":{}}"#)
                .unwrap(),
            EventSubMessage::Keepalive
        );
        assert_eq!(
            parse_message(r#"{"metadata":{"message_type":"session_reconnect"},"payload":{"session":{"reconnect_url":"wss://next"}}}"#).unwrap(),
            EventSubMessage::Reconnect { url: "wss://next".to_owned() }
        );
        assert_eq!(
            parse_message(r#"{"metadata":{"message_type":"revocation"},"payload":{"subscription":{"type":"channel.follow","status":"authorization_revoked"}}}"#).unwrap(),
            EventSubMessage::Revocation {
                subscription_type: "channel.follow".to_owned(),
                status: "authorization_revoked".to_owned()
            }
        );
        assert!(parse_message("not json").is_err());
        assert!(
            parse_message(r#"{"metadata":{"message_type":"session_welcome"},"payload":{}}"#)
                .is_err()
        );
    }

    #[test]
    fn accepts_only_secure_twitch_reconnect_urls() {
        for url in [
            "wss://eventsub.wss.twitch.tv/ws?id=abc",
            "wss://EventSub.WSS.Twitch.TV/ws",
            "wss://eventsub.wss.twitch.tv:443/ws",
        ] {
            assert!(is_twitch_reconnect_url(url), "{url}");
        }
        for url in [
            "ws://eventsub.wss.twitch.tv/ws",
            "https://eventsub.wss.twitch.tv/ws",
            "wss://twitch.tv.example.com/ws",
            "wss://eviltwitch.tv/ws",
            "wss://eventsub.wss.twitch.tv.example.com/ws",
            "wss://eventsub.wss.twitch.tv@example.com/ws",
            "wss:///ws",
            "not a url",
            "",
        ] {
            assert!(!is_twitch_reconnect_url(url), "{url}");
        }
    }

    #[test]
    fn refuses_to_reconnect_to_an_unexpected_address() {
        let reconnect = json!({
            "metadata": { "message_type": "session_reconnect" },
            "payload": { "session": { "reconnect_url": "ws://127.0.0.1:1/ws" } },
        })
        .to_string();
        let (url, server) = fake_server(vec![welcome("session"), reconnect]);
        let fixture = account_fixture("eventsub-reconnect", true, &[(202, r#"{"data":[]}"#)]);
        let helix = Arc::new(HelixClient::new(
            fixture.http.clone(),
            fixture.account.clone(),
        ));
        let client = EventSubClient::new(
            fixture.account.clone(),
            helix,
            Arc::new(EventBroadcaster::default()),
            &url,
        );
        let mut failures = 0;
        let login = fixture.account.credentials().unwrap();
        let error = client.run_session(&login, &mut failures).unwrap_err();
        assert!(
            error.contains("unexpected address: ws://127.0.0.1:1/ws"),
            "{error}"
        );
        server.join().unwrap();
    }

    #[test]
    fn gives_up_when_the_handshake_stalls() {
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let url = format!("ws://{}", listener.local_addr().unwrap());
        let server = thread::spawn(move || {
            let (mut stream, _) = listener.accept().unwrap();
            let _ = io::Read::read_to_end(&mut stream, &mut Vec::new());
        });
        let started = std::time::Instant::now();
        let error = connect(&url).err().unwrap();
        assert!(started.elapsed() < HANDSHAKE_TIMEOUT * 3, "{error}");
        assert!(
            error.starts_with(&format!("connecting to {url} failed")),
            "{error}"
        );
        server.join().unwrap();
    }

    #[test]
    fn subscribes_publishes_follows_and_follows_reconnects() {
        let (second_url, second_server) =
            fake_server(vec![welcome("session-2"), follow("SecondFollower")]);
        let reconnect = json!({
            "metadata": { "message_type": "session_reconnect" },
            "payload": { "session": { "reconnect_url": second_url } },
        })
        .to_string();
        let (first_url, first_server) = fake_server(vec![
            welcome("session-1"),
            follow("FirstFollower"),
            reconnect,
        ]);

        let accepted = (202, r#"{"data":[]}"#);
        let forbidden = (403, r#"{"error":"Forbidden"}"#);
        let fixture = account_fixture(
            "eventsub",
            true,
            &[
                accepted, forbidden, accepted, accepted, accepted, accepted, accepted,
            ],
        );
        let events = Arc::new(EventBroadcaster::default());
        let alerts = events.subscribe();
        let helix = Arc::new(HelixClient::new(
            fixture.http.clone(),
            fixture.account.clone(),
        ));
        let mut client = EventSubClient::new(fixture.account.clone(), helix, events, &first_url);
        client.is_allowed_reconnect = |url| url.starts_with("ws://127.0.0.1:");
        let login = fixture.account.credentials().unwrap();
        let session = thread::spawn(move || {
            let mut failures = 3;
            let result = client.run_session(&login, &mut failures);
            (result, failures)
        });

        let first = alerts.recv_timeout(Duration::from_secs(5)).unwrap();
        let second = alerts.recv_timeout(Duration::from_secs(5)).unwrap();
        assert!(first.contains(r#""userName":"FirstFollower""#));
        assert!(second.contains(r#""userName":"SecondFollower""#));

        first_server.join().unwrap();
        second_server.join().unwrap();
        let (result, failures) = session.join().unwrap();
        assert!(result.is_err());
        assert_eq!(failures, 0);

        let requests = fixture.http.requests.lock().unwrap();
        let subscriptions: Vec<&String> = requests
            .iter()
            .filter(|request| request.contains("eventsub/subscriptions"))
            .collect();
        assert_eq!(subscriptions.len(), 7);
        assert!(
            subscriptions
                .iter()
                .all(|request| request.contains(r#""session_id":"session-1""#))
        );
        assert!(subscriptions[0].contains(r#""moderator_user_id":"42""#));
        assert!(subscriptions[1].contains(r#""type":"channel.chat.notification""#));
        assert!(subscriptions[1].contains(r#""user_id":"42""#));
        assert!(subscriptions[6].contains(r#""to_broadcaster_user_id":"42""#));
        assert!(subscriptions[4].contains(r#""type":"channel.goal.progress""#));
    }

    #[test]
    fn ends_the_session_after_a_new_login_of_the_same_account() {
        let accepted = (202, r#"{"data":[]}"#);
        let fixture = account_fixture("eventsub-relogin", true, &[accepted; 7]);
        let account = TwitchAccount::with_time_unit(
            fixture.http.clone(),
            Some("client".to_owned()),
            &fixture.directory,
            Arc::new(EventBroadcaster::default()),
            Duration::from_millis(5),
        );
        let helix = Arc::new(HelixClient::new(fixture.http.clone(), account.clone()));
        let (url, server) = keepalive_server();
        let client = EventSubClient::new(
            account.clone(),
            helix,
            Arc::new(EventBroadcaster::default()),
            &url,
        );
        let login = account.credentials().unwrap();
        let session = {
            let login = login.clone();
            thread::spawn(move || client.run_session(&login, &mut 0))
        };
        let subscription_count = || {
            fixture
                .http
                .requests
                .lock()
                .unwrap()
                .iter()
                .filter(|request| request.contains("eventsub/subscriptions"))
                .count()
        };
        wait_until(|| subscription_count() == 7);
        thread::sleep(Duration::from_millis(100));
        assert!(
            !session.is_finished(),
            "keepalives must not end the session"
        );

        for (status, body) in [
            (
                200,
                r#"{"device_code":"dc","expires_in":1800,"interval":1,"user_code":"ABCD","verification_uri":"https://www.twitch.tv/activate?device-code=ABCD"}"#,
            ),
            (
                200,
                r#"{"access_token":"new","refresh_token":"new-refresh","expires_in":14000,"scope":[],"token_type":"bearer"}"#,
            ),
            (
                200,
                r#"{"client_id":"client","login":"streamer","scopes":[],"user_id":"42","expires_in":14000}"#,
            ),
        ] {
            fixture.http.push(status, body);
        }
        account.login();
        wait_until(|| session.is_finished());

        assert_eq!(session.join().unwrap(), Ok(()));
        let current = account.credentials().unwrap();
        assert_eq!(
            (current.user_id.as_str(), current.access_token.as_str()),
            ("42", "new")
        );
        assert_ne!(current.login_generation, login.login_generation);
        assert_eq!(subscription_count(), 7);
        server.join().unwrap();
    }

    #[test]
    fn fails_only_when_every_subscription_fails() {
        let (url, server) = fake_server(vec![welcome("session")]);
        let fixture = account_fixture(
            "eventsub-forbidden",
            true,
            &[(403, r#"{"error":"Forbidden"}"#)],
        );
        let helix = Arc::new(HelixClient::new(
            fixture.http.clone(),
            fixture.account.clone(),
        ));
        let client = EventSubClient::new(
            fixture.account.clone(),
            helix,
            Arc::new(EventBroadcaster::default()),
            &url,
        );
        let mut failures = 3;
        let login = fixture.account.credentials().unwrap();
        let error = client.run_session(&login, &mut failures).unwrap_err();
        assert!(error.contains("channel.follow: the login lacks the permission"));
        assert_eq!(failures, 3);
        server.join().unwrap();
    }
}
