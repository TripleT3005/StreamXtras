mod alerts;
mod events;
mod language;
mod media;
mod settings;
mod speech;
mod static_files;
#[cfg(test)]
mod tests;
mod twitch;
mod update;

use std::io::{self, Read};
use std::net::{Shutdown, TcpListener, TcpStream};
use std::path::PathBuf;
use std::sync::{Arc, Mutex};
use std::thread;
use std::time::{Duration, Instant};

use percent_encoding::percent_decode_str;
use tungstenite::handshake::derive_accept_key;

use crate::alert_control::AlertControl;
use crate::config::Config;
use crate::events::EventBroadcaster;
use crate::http::{self, Method, ParseError, Request, Response};
use crate::stats::Stats;
use crate::tts;
use crate::twitch::account::TwitchAccount;
use crate::twitch::helix::HelixClient;
use crate::update::UpdateChecker;

// Constants
pub const APP_NAME: &str = "streamxtras";
const VERSION: &str = env!("CARGO_PKG_VERSION");
const READ_TIMEOUT: Duration = Duration::from_secs(10);
// A browser source that stops reading (frozen or hidden in OBS) would otherwise block its event
// stream thread forever, and events would pile up in its channel.
const WRITE_TIMEOUT: Duration = Duration::from_secs(30);
const KEEPALIVE_INTERVAL: Duration = Duration::from_secs(15);
// Closing a socket while request data is still unread makes the OS reset the connection, and the
// client then drops the error response it already got. Discarding the rest of a rejected request
// lets the client see it; the bounds keep a sender from holding the connection open.
const DRAIN_LIMIT_BYTES: u64 = 4 * 1024 * 1024;
const DRAIN_TIMEOUT: Duration = Duration::from_secs(2);
const DRAIN_CHUNK_BYTES: usize = 8192;
const MAX_OVERLAY_ID_LENGTH: usize = 40;
const MEDIA_UPLOAD_PATH: &str = "/api/media";
const FAVICON: &[u8] = include_bytes!("../../../assets/icons/icon.svg");

// Types
pub struct AppState {
    pub port: u16,
    pub web_root: PathBuf,
    pub config_dir: PathBuf,
    pub config: Mutex<Config>,
    pub events: Arc<EventBroadcaster>,
    pub twitch: Arc<TwitchAccount>,
    pub helix: Arc<HelixClient>,
    pub stats: Arc<Stats>,
    pub alert_control: Arc<AlertControl>,
    pub update: Arc<UpdateChecker>,
}

enum Outcome {
    Reply(Response),
    EventStream,
    WebSocket { accept_key: String },
}

// Server
pub fn start(listener: TcpListener, state: Arc<AppState>) -> io::Result<()> {
    thread::Builder::new()
        .name("http".to_owned())
        .spawn(move || {
            for stream in listener.incoming().flatten() {
                let state = Arc::clone(&state);
                let _ = thread::Builder::new()
                    .name("http-connection".to_owned())
                    .spawn(move || handle_connection(&stream, &state));
            }
        })?;
    Ok(())
}

fn handle_connection(stream: &TcpStream, state: &AppState) {
    set_timeouts(stream);
    let request = match http::read_request(stream, body_limit) {
        Ok(request) => request,
        Err(error) => {
            reject_request(stream, &error);
            return;
        }
    };
    match route(&request, state) {
        Outcome::Reply(response) => {
            let _ = http::write_response(stream, &response);
        }
        Outcome::EventStream => events::stream_events(stream, state),
        Outcome::WebSocket { accept_key } => events::stream_websocket(stream, state, &accept_key),
    }
}

fn reject_request(stream: &TcpStream, error: &ParseError) {
    let response = match error {
        ParseError::TooLarge => Response::text(413, "Request too large"),
        ParseError::Malformed => Response::text(400, "Bad request"),
        ParseError::Io(_) => return,
    };
    if http::write_response(stream, &response).is_ok() {
        drain_rejected_request(stream);
    }
}

fn drain_rejected_request(stream: &TcpStream) -> u64 {
    let _ = stream.shutdown(Shutdown::Write);
    let deadline = Instant::now() + DRAIN_TIMEOUT;
    let mut rest = stream.take(DRAIN_LIMIT_BYTES);
    let mut chunk = [0; DRAIN_CHUNK_BYTES];
    let mut drained = 0;
    loop {
        let remaining = deadline.saturating_duration_since(Instant::now());
        if remaining.is_zero() || stream.set_read_timeout(Some(remaining)).is_err() {
            return drained;
        }
        match rest.read(&mut chunk) {
            Ok(0) | Err(_) => return drained,
            Ok(read) => drained += read as u64,
        }
    }
}

fn set_timeouts(stream: &TcpStream) {
    let _ = stream.set_read_timeout(Some(READ_TIMEOUT));
    let _ = stream.set_write_timeout(Some(WRITE_TIMEOUT));
}

// Other websites cannot send a PUT without a CORS preflight, but they can send a simple
// POST, which would be buffered in full before the origin check rejects it.
fn body_limit(method: Method, path: &str) -> usize {
    if method == Method::Put && path == MEDIA_UPLOAD_PATH {
        http::MAX_UPLOAD_BYTES
    } else {
        http::MAX_BODY_BYTES
    }
}

// Routing
fn route(request: &Request, state: &AppState) -> Outcome {
    if !is_local_origin(request.header("host"), state.port, "") {
        return Outcome::Reply(Response::text(421, "Misdirected request"));
    }
    let path = request.path.as_str();
    if let Some(rejection) = check_write_request(request, state, path) {
        return Outcome::Reply(rejection);
    }
    if is_foreign_api_read(request, path) {
        return Outcome::Reply(Response::text(403, "Forbidden"));
    }
    let overlay_id = overlay_settings_id(path);
    let response = match (request.method, path, overlay_id) {
        (Method::Get, "/", _) => Response::redirect("/settings/"),
        (Method::Get, "/favicon.svg", _) => Response::new(200, "image/svg+xml", FAVICON),
        (Method::Get, "/api/health", _) => Response::json(
            200,
            &serde_json::json!({ "name": APP_NAME, "version": VERSION }),
        ),
        (Method::Get, "/api/events", _) => return event_outcome(request, state.port),
        (Method::Get, "/api/twitch", _) => twitch::twitch_status(&state.twitch.status()),
        (Method::Put, "/api/twitch/login", _) => twitch::twitch_status(&state.twitch.login()),
        (Method::Put, "/api/twitch/logout", _) => twitch::twitch_status(&state.twitch.logout()),
        (Method::Put, "/api/alerts/test", _) => alerts::send_test_alert(request, state),
        (Method::Get, "/api/update", _) => update::update_status(state),
        (Method::Put, "/api/update", _) => update::set_update_check(request, state),
        (Method::Get, "/api/alerts/control", _) => {
            Response::json(200, &state.alert_control.status())
        }
        (Method::Put, "/api/alerts/control", _) => alerts::control_alerts(request, state),
        (Method::Get, "/api/language", _) => language::language_status(state),
        (Method::Put, "/api/language", _) => language::set_language(request, state),
        (Method::Get, "/api/stats", _) => Response::json(200, &state.stats.snapshot()),
        (Method::Get, "/api/tts/voices", _) => {
            Response::json(200, &serde_json::json!(tts::voices()))
        }
        (Method::Put, "/api/tts", _) => speech::speak(request),
        (Method::Get, "/api/media", _) => media::list_media(state),
        (Method::Put, MEDIA_UPLOAD_PATH, _) => media::upload_media(request, state),
        (Method::Delete, _, _) if path.starts_with("/api/media/") => {
            media::delete_media(state, &path["/api/media/".len()..])
        }
        (Method::Get, _, None) if path.starts_with("/media/") => {
            media::serve_media(state, &path["/media/".len()..])
        }
        (Method::Get, _, Some(id)) => settings::get_overlay_settings(state, id),
        (Method::Put, _, Some(id)) => settings::put_overlay_settings(request, state, id),
        (Method::Get, _, None) if path.starts_with("/api/twitch/") => {
            twitch::twitch_data(state, path)
        }
        (Method::Get, _, None) if path.starts_with("/api/") => Response::text(404, "Not found"),
        (Method::Get, _, None) => static_files::serve_static(&state.web_root, path, &request.query),
        _ => Response::text(405, "Method not allowed"),
    };
    Outcome::Reply(response)
}

// Browsers open at most six HTTP/1.1 connections per host, and every event stream keeps one;
// WebSockets do not count against that limit. Event streams remain for overlay pages that were
// loaded from an earlier version.
fn event_outcome(request: &Request, port: u16) -> Outcome {
    let is_upgrade = request
        .header("upgrade")
        .is_some_and(|value| value.eq_ignore_ascii_case("websocket"));
    if !is_upgrade {
        return Outcome::EventStream;
    }
    // Unlike event streams, WebSockets are not limited by CORS, so any website could read the
    // events without this check.
    if !is_local_origin(request.header("origin"), port, "http://") {
        return Outcome::Reply(Response::text(403, "Forbidden"));
    }
    match request.header("sec-websocket-key") {
        Some(key) if request.header("sec-websocket-version") == Some("13") => Outcome::WebSocket {
            accept_key: derive_accept_key(key.as_bytes()),
        },
        _ => Outcome::Reply(Response::text(400, "Bad request")),
    }
}

fn is_local_origin(value: Option<&str>, port: u16, scheme: &str) -> bool {
    value.is_some_and(|value| {
        let value = value.to_ascii_lowercase();
        value == format!("{scheme}127.0.0.1:{port}") || value == format!("{scheme}localhost:{port}")
    })
}

fn overlay_settings_id(path: &str) -> Option<&str> {
    let id = path
        .strip_prefix("/api/overlays/")?
        .strip_suffix("/settings")?;
    let is_valid = !id.is_empty()
        && id.len() <= MAX_OVERLAY_ID_LENGTH
        && id
            .bytes()
            .all(|byte| byte.is_ascii_lowercase() || byte.is_ascii_digit() || byte == b'-');
    is_valid.then_some(id)
}

// Helpers
// A GET needs no CORS preflight, so any website could otherwise make the companion app call the
// Twitch API with the user's token, for example through an image. Browsers mark such requests in
// Sec-Fetch-Site; the settings page and overlays send same-origin, a typed address none, and
// clients other than browsers no header at all.
fn is_foreign_api_read(request: &Request, path: &str) -> bool {
    request.method == Method::Get
        && path.starts_with("/api/")
        && request.header("sec-fetch-site").is_some_and(|site| {
            site.eq_ignore_ascii_case("cross-site") || site.eq_ignore_ascii_case("same-site")
        })
}

fn check_write_request(request: &Request, state: &AppState, path: &str) -> Option<Response> {
    if request.method == Method::Get {
        return None;
    }
    if !is_local_origin(request.header("origin"), state.port, "http://") {
        return Some(Response::text(403, "Forbidden"));
    }
    let expects_json = request.method == Method::Put && path != MEDIA_UPLOAD_PATH;
    if expects_json
        && !request
            .header("content-type")
            .is_some_and(|value| value.starts_with("application/json"))
    {
        return Some(Response::text(415, "Expected application/json"));
    }
    None
}

fn decode_component(value: &str) -> String {
    percent_decode_str(value).decode_utf8_lossy().into_owned()
}

fn lock(config: &Mutex<Config>) -> std::sync::MutexGuard<'_, Config> {
    config
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner)
}
