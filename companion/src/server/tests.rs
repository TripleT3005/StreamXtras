use std::fs;
use std::io::Write as _;

use tungstenite::client::IntoClientRequest;

use super::media::query_value;
use super::*;
use crate::config;
use crate::twitch::auth::tests::FakeHttp;

const PORT: u16 = 47_820;

struct TestState {
    state: AppState,
    root: PathBuf,
}

impl Drop for TestState {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.root);
    }
}

fn test_state(name: &str) -> TestState {
    let root =
        std::env::temp_dir().join(format!("streamxtras-server-{name}-{}", std::process::id()));
    let _ = fs::remove_dir_all(&root);
    let web_root = root.join("web");
    fs::create_dir_all(web_root.join("chatbox")).unwrap();
    fs::write(web_root.join("chatbox").join("index.html"), "<p>chat</p>").unwrap();
    fs::write(web_root.join("chatbox").join("chatbox.css"), "p{}").unwrap();
    fs::write(root.join("secret.txt"), "secret").unwrap();
    let twitch = TwitchAccount::new(
        Arc::new(FakeHttp::default()),
        None,
        &root,
        Arc::new(EventBroadcaster::default()),
    );
    TestState {
        state: AppState {
            port: PORT,
            web_root,
            config_dir: root.join("config"),
            config: Mutex::new(Config::default()),
            events: Arc::new(EventBroadcaster::default()),
            twitch: twitch.clone(),
            helix: Arc::new(HelixClient::new(
                Arc::new(FakeHttp::default()),
                twitch.clone(),
            )),
            stats: Stats::new(
                &root,
                Arc::new(EventBroadcaster::default()),
                twitch.clone(),
                Arc::new(HelixClient::new(Arc::new(FakeHttp::default()), twitch)),
            ),
            alert_control: AlertControl::new(Arc::new(EventBroadcaster::default())),
            update: Arc::new(UpdateChecker::new(
                Arc::new(FakeHttp::default()),
                &std::env::temp_dir(),
                "0.0.0",
            )),
        },
        root,
    }
}

fn request(raw: &str) -> Request {
    http::read_request(raw.as_bytes(), body_limit).unwrap()
}

fn get(path: &str) -> Request {
    request(&format!(
        "GET {path} HTTP/1.1\r\nHost: 127.0.0.1:{PORT}\r\n\r\n"
    ))
}

fn put(path: &str, origin: &str, content_type: &str, body: &str) -> Request {
    request(&format!(
        "PUT {path} HTTP/1.1\r\nHost: 127.0.0.1:{PORT}\r\nOrigin: {origin}\r\nContent-Type: {content_type}\r\nContent-Length: {}\r\n\r\n{body}",
        body.len()
    ))
}

fn reply(request: &Request, state: &AppState) -> Response {
    match route(request, state) {
        Outcome::Reply(response) => response,
        Outcome::EventStream | Outcome::WebSocket { .. } => panic!("unexpected event stream"),
    }
}

#[test]
fn decodes_query_values_and_path_segments() {
    assert_eq!(
        query_value("x=1&name=a%20b+c%2B.png", "name").as_deref(),
        Some("a b c+.png")
    );
    assert_eq!(query_value("rename=a.png", "name"), None);
    assert_eq!(query_value("", "name"), None);
    assert_eq!(decode_component("j%C3%A4ger"), "jäger");
    assert_eq!(decode_component("bad%zz"), "bad%zz");
}

#[test]
fn rejects_foreign_hosts() {
    let test = test_state("host");
    let foreign = request("GET /api/health HTTP/1.1\r\nHost: evil.example:47820\r\n\r\n");
    assert_eq!(reply(&foreign, &test.state).status, 421);
    let missing = request("GET /api/health HTTP/1.1\r\n\r\n");
    assert_eq!(reply(&missing, &test.state).status, 421);
    assert_eq!(reply(&get("/api/health"), &test.state).status, 200);
}

#[test]
fn rejects_api_reads_from_other_sites() {
    let test = test_state("fetch-site");
    let fetch = |path: &str, site: &str| {
        request(&format!(
            "GET {path} HTTP/1.1\r\nHost: 127.0.0.1:{PORT}\r\nSec-Fetch-Site: {site}\r\n\r\n"
        ))
    };
    for site in ["cross-site", "same-site", "Cross-Site"] {
        for path in ["/api/twitch/users/abc", "/api/health", "/api/stats"] {
            assert_eq!(
                reply(&fetch(path, site), &test.state).status,
                403,
                "{site} {path}"
            );
        }
        assert_eq!(
            reply(&fetch("/chatbox/", site), &test.state).status,
            200,
            "{site}"
        );
    }
    for site in ["same-origin", "none"] {
        assert_eq!(
            reply(&fetch("/api/health", site), &test.state).status,
            200,
            "{site}"
        );
    }
    assert_eq!(reply(&get("/api/health"), &test.state).status, 200);
}

#[test]
fn serves_static_files_and_redirects_directories() {
    let test = test_state("static");
    let page = reply(&get("/chatbox/"), &test.state);
    assert_eq!(
        (page.status, page.content_type, page.body.as_slice()),
        (200, "text/html; charset=utf-8", &b"<p>chat</p>"[..])
    );
    assert_eq!(
        reply(&get("/chatbox/chatbox.css?v=1"), &test.state).content_type,
        "text/css; charset=utf-8"
    );
    let redirect = reply(&get("/chatbox"), &test.state);
    assert_eq!(redirect.status, 302);
    assert_eq!(redirect.headers, vec![("Location", "/chatbox/".to_owned())]);
    assert_eq!(
        reply(&get("/chatbox?channel=example&limit=5"), &test.state).headers,
        vec![("Location", "/chatbox/?channel=example&limit=5".to_owned())]
    );
    assert_eq!(
        reply(&get("/"), &test.state).headers,
        vec![("Location", "/settings/".to_owned())]
    );
    for path in [
        "//chatbox",
        "//chatbox/",
        "/chatbox//",
        "/chatbox//chatbox.css",
    ] {
        let response = reply(&get(path), &test.state);
        assert_eq!(
            (response.status, response.headers.len()),
            (404, 0),
            "{path}"
        );
    }
}

#[test]
fn serves_the_favicon_from_the_logo() {
    let test = test_state("favicon");
    let favicon = reply(&get("/favicon.svg"), &test.state);
    assert_eq!(
        (
            favicon.status,
            favicon.content_type,
            favicon.body.as_slice()
        ),
        (200, "image/svg+xml", FAVICON)
    );
}

#[test]
fn blocks_paths_outside_the_web_root() {
    let test = test_state("traversal");
    for path in [
        "/../secret.txt",
        "/chatbox/../../secret.txt",
        "/%2e%2e/secret.txt",
        "/..\\secret.txt",
        "/.hidden",
        "/C:/Windows/win.ini",
        "/missing.js",
    ] {
        assert_eq!(reply(&get(path), &test.state).status, 404, "{path}");
    }
}

#[test]
fn stores_and_returns_overlay_settings() {
    let test = test_state("settings");
    let events = test.state.events.subscribe();
    let origin = format!("http://127.0.0.1:{PORT}");
    let saved = reply(
        &put(
            "/api/overlays/chatbox/settings",
            &origin,
            "application/json",
            r#"{"channel":"test"}"#,
        ),
        &test.state,
    );
    assert_eq!(saved.status, 200);
    let loaded = reply(&get("/api/overlays/chatbox/settings"), &test.state);
    assert_eq!(loaded.body, br#"{"channel":"test"}"#);
    assert!(
        events
            .try_recv()
            .unwrap()
            .contains(r#""overlay":"chatbox""#)
    );
    let (stored, _) = config::load_or_create(&test.state.config_dir).unwrap();
    assert_eq!(stored.overlays["chatbox"]["channel"], "test");
    assert_eq!(
        reply(&get("/api/overlays/unknown/settings"), &test.state).body,
        b"{}"
    );
}

#[test]
fn protects_settings_against_foreign_pages() {
    let test = test_state("csrf");
    let path = "/api/overlays/chatbox/settings";
    let origin = format!("http://localhost:{PORT}");
    assert_eq!(
        reply(
            &put(path, "https://evil.example", "application/json", "{}"),
            &test.state
        )
        .status,
        403
    );
    assert_eq!(
        reply(&put(path, &origin, "text/plain", "{}"), &test.state).status,
        415
    );
    assert_eq!(
        reply(&put(path, &origin, "application/json", "[1]"), &test.state).status,
        400
    );
    let no_origin = request(&format!(
        "PUT {path} HTTP/1.1\r\nHost: 127.0.0.1:{PORT}\r\nContent-Type: application/json\r\nContent-Length: 2\r\n\r\n{{}}"
    ));
    assert_eq!(reply(&no_origin, &test.state).status, 403);
}

#[test]
fn validates_overlay_ids() {
    assert_eq!(
        overlay_settings_id("/api/overlays/chatbox/settings"),
        Some("chatbox")
    );
    assert_eq!(
        overlay_settings_id("/api/overlays/alert-box-2/settings"),
        Some("alert-box-2")
    );
    assert_eq!(overlay_settings_id("/api/overlays//settings"), None);
    assert_eq!(overlay_settings_id("/api/overlays/Chat/settings"), None);
    assert_eq!(overlay_settings_id("/api/overlays/a/b/settings"), None);
}

#[test]
fn exposes_the_twitch_status_and_protects_login() {
    let test = test_state("twitch");
    let status = reply(&get("/api/twitch"), &test.state);
    assert_eq!(status.body, br#"{"state":"notConfigured"}"#);
    let origin = format!("http://127.0.0.1:{PORT}");
    assert_eq!(
        reply(
            &put(
                "/api/twitch/login",
                "https://evil.example",
                "application/json",
                "{}"
            ),
            &test.state
        )
        .status,
        403
    );
    let login = reply(
        &put("/api/twitch/login", &origin, "application/json", "{}"),
        &test.state,
    );
    assert_eq!(
        (login.status, login.body.as_slice()),
        (200, &br#"{"state":"notConfigured"}"#[..])
    );
    assert_eq!(
        reply(
            &put("/api/twitch/logout", &origin, "text/plain", "{}"),
            &test.state
        )
        .status,
        415
    );
}

#[test]
fn serves_twitch_data_only_when_logged_in() {
    let test = test_state("twitch-data");
    let badges = reply(&get("/api/twitch/badges/global"), &test.state);
    assert_eq!(
        (badges.status, badges.body.as_slice()),
        (503, &br#"{"error":"notLoggedIn"}"#[..])
    );
    assert_eq!(
        reply(&get("/api/twitch/users/abc"), &test.state).status,
        404
    );
    assert_eq!(reply(&get("/api/twitch/unknown"), &test.state).status, 404);
}

#[test]
fn controls_alerts_from_the_settings_page_only() {
    let test = test_state("control");
    let origin = format!("http://127.0.0.1:{PORT}");
    let control = |origin: &str, body: &str| {
        reply(
            &put("/api/alerts/control", origin, "application/json", body),
            &test.state,
        )
    };
    assert_eq!(
        control("https://evil.example", r#"{"action":"pause"}"#).status,
        403
    );
    assert_eq!(control(&origin, r#"{"action":"stop"}"#).status, 400);
    let replay = control(&origin, r#"{"action":"replay"}"#);
    assert_eq!(
        (replay.status, replay.body.as_slice()),
        (409, &br#"{"error":"noAlertToReplay"}"#[..])
    );
    let paused = control(&origin, r#"{"action":"pause"}"#);
    assert_eq!(paused.status, 200);
    assert!(
        reply(&get("/api/alerts/control"), &test.state)
            .body
            .starts_with(br#"{"hasLastAlert":false,"paused":true}"#)
    );
}

#[test]
fn speaks_only_for_local_pages() {
    let test = test_state("speech");
    let origin = format!("http://127.0.0.1:{PORT}");
    let speak = |origin: &str, body: &str| {
        reply(
            &put("/api/tts", origin, "application/json", body),
            &test.state,
        )
    };
    assert_eq!(
        speak("https://evil.example", r#"{"text":"Hi"}"#).status,
        403
    );
    assert_eq!(speak(&origin, r#"{"text":"  "}"#).status, 400);
    if cfg!(windows) {
        let spoken = speak(&origin, r#"{"text":"Hi"}"#);
        assert_eq!((spoken.status, spoken.content_type), (200, "audio/wav"));
    }
    assert!(
        reply(&get("/api/tts/voices"), &test.state)
            .body
            .starts_with(b"[")
    );
}

#[test]
fn sends_test_alerts_from_the_settings_page_only() {
    let test = test_state("test-alert");
    let alerts = test.state.events.subscribe();
    let origin = format!("http://127.0.0.1:{PORT}");
    let sent = reply(
        &put(
            "/api/alerts/test",
            &origin,
            "application/json",
            r#"{"type":"follow"}"#,
        ),
        &test.state,
    );
    assert_eq!(sent.status, 200);
    assert!(alerts.try_recv().unwrap().starts_with(
        "event: alert
"
    ));
    assert_eq!(
        reply(
            &put(
                "/api/alerts/test",
                &origin,
                "application/json",
                r#"{"type":"host"}"#
            ),
            &test.state
        )
        .status,
        400
    );
    let cheer = reply(
        &put(
            "/api/alerts/test",
            &origin,
            "application/json",
            r#"{"type":"cheer","amount":67,"userName":"Friend"}"#,
        ),
        &test.state,
    );
    let cheer: serde_json::Value = serde_json::from_slice(&cheer.body).unwrap();
    assert_eq!(
        (&cheer["amount"], &cheer["userName"], &cheer["userLogin"]),
        (
            &serde_json::json!(67),
            &serde_json::json!("Friend"),
            &serde_json::json!("friend")
        )
    );
    assert_eq!(
        reply(
            &put(
                "/api/alerts/test",
                "https://evil.example",
                "application/json",
                r#"{"type":"follow"}"#
            ),
            &test.state
        )
        .status,
        403
    );
}

fn upload(origin: &str, name: &str, body: &[u8]) -> Request {
    let mut raw = format!(
        "PUT /api/media?name={name} HTTP/1.1\r\nHost: 127.0.0.1:{PORT}\r\nOrigin: {origin}\r\nContent-Type: application/octet-stream\r\nContent-Length: {}\r\n\r\n",
        body.len()
    )
    .into_bytes();
    raw.extend_from_slice(body);
    http::read_request(raw.as_slice(), body_limit).unwrap()
}

#[test]
fn uploads_lists_serves_and_deletes_media() {
    let test = test_state("media");
    let origin = format!("http://127.0.0.1:{PORT}");
    let png = b"\x89PNG\r\n\x1a\n\0\0\0\rIHDR";
    let uploaded = reply(&upload(&origin, "My%20Image.png", png), &test.state);
    assert_eq!(uploaded.status, 201);
    let stored: serde_json::Value = serde_json::from_slice(&uploaded.body).unwrap();
    let file = stored["file"].as_str().unwrap().to_owned();
    assert!(file.starts_with("my-image-"));

    let listed = reply(&get("/api/media"), &test.state);
    assert!(String::from_utf8(listed.body).unwrap().contains(&file));
    let served = reply(&get(&format!("/media/{file}")), &test.state);
    assert_eq!(
        (served.status, served.content_type, served.body.as_slice()),
        (200, "image/png", &png[..])
    );

    let delete = request(&format!(
        "DELETE /api/media/{file} HTTP/1.1\r\nHost: 127.0.0.1:{PORT}\r\nOrigin: {origin}\r\n\r\n"
    ));
    assert_eq!(reply(&delete, &test.state).status, 204);
    assert_eq!(
        reply(&get(&format!("/media/{file}")), &test.state).status,
        404
    );
}

#[test]
fn allows_large_bodies_only_for_media_uploads_by_put() {
    let test = test_state("media-large");
    let origin = format!("http://127.0.0.1:{PORT}");
    let mut png = b"\x89PNG\r\n\x1a\n\0\0\0\rIHDR".to_vec();
    png.resize(http::MAX_BODY_BYTES + 1, 0);
    assert_eq!(
        reply(&upload(&origin, "large.png", &png), &test.state).status,
        201
    );

    let mut post = format!(
        "POST {MEDIA_UPLOAD_PATH} HTTP/1.1\r\nHost: 127.0.0.1:{PORT}\r\nContent-Type: text/plain\r\nContent-Length: {}\r\n\r\n",
        http::MAX_BODY_BYTES + 1
    )
    .into_bytes();
    post.resize(post.len() + http::MAX_BODY_BYTES + 1, b'x');
    assert!(matches!(
        http::read_request(post.as_slice(), body_limit),
        Err(ParseError::TooLarge)
    ));
}

#[test]
fn rejects_unsafe_media_requests() {
    let test = test_state("media-reject");
    let origin = format!("http://127.0.0.1:{PORT}");
    let unsupported = reply(
        &upload(&origin, "x.svg", b"<svg onload=alert(1)>"),
        &test.state,
    );
    assert_eq!(
        (unsupported.status, unsupported.body.as_slice()),
        (
            415,
            &br#"{"error":"unsupportedFormat","formats":["MP3","OGG","WAV","PNG","GIF","WebP","JPEG","MP4","WebM"]}"#[..]
        )
    );
    assert_eq!(
        reply(
            &upload("https://evil.example", "x.png", b"\x89PNG\r\n\x1a\n"),
            &test.state
        )
        .status,
        403
    );
    assert_eq!(
        reply(&get("/media/..%2Fconfig.json"), &test.state).status,
        404
    );
    assert_eq!(
        reply(&get("/media/twitch-token.json"), &test.state).status,
        404
    );
    let foreign_delete = request(&format!(
        "DELETE /api/media/a-1.png HTTP/1.1\r\nHost: 127.0.0.1:{PORT}\r\nOrigin: https://evil.example\r\n\r\n"
    ));
    assert_eq!(reply(&foreign_delete, &test.state).status, 403);
}

fn websocket_upgrade(origin: &str, version: &str) -> Request {
    // The key of the example handshake in RFC 6455
    request(&format!(
        "GET /api/events HTTP/1.1\r\nHost: 127.0.0.1:{PORT}\r\n{origin}Upgrade: websocket\r\nConnection: Upgrade\r\nSec-WebSocket-Key: dGhlIHNhbXBsZSBub25jZQ==\r\nSec-WebSocket-Version: {version}\r\n\r\n"
    ))
}

#[test]
fn starts_event_streams() {
    let test = test_state("events");
    assert!(matches!(
        route(&get("/api/events"), &test.state),
        Outcome::EventStream
    ));
    let upgrade = websocket_upgrade(&format!("Origin: http://localhost:{PORT}\r\n"), "13");
    assert!(matches!(
        route(&upgrade, &test.state),
        Outcome::WebSocket { accept_key } if accept_key == "s3pPLMBiTxaQ9kYGzzhZRbK+xOo="
    ));
}

#[test]
fn accepts_websockets_from_local_pages_only() {
    let test = test_state("websocket-origin");
    for origin in ["Origin: https://evil.example\r\n", "Origin: null\r\n", ""] {
        let upgrade = websocket_upgrade(origin, "13");
        assert_eq!(reply(&upgrade, &test.state).status, 403, "{origin}");
    }
    let old_version = websocket_upgrade(&format!("Origin: http://127.0.0.1:{PORT}\r\n"), "8");
    assert_eq!(reply(&old_version, &test.state).status, 400);
}

#[test]
fn streams_events_over_a_websocket_until_the_page_closes_it() {
    let test = test_state("websocket");
    let state = &test.state;
    let (client, server) = connected_pair();
    client
        .set_read_timeout(Some(Duration::from_millis(200)))
        .unwrap();
    thread::scope(|scope| {
        let connection = scope.spawn(move || handle_connection(&server, state));
        let mut request = format!("ws://127.0.0.1:{PORT}/api/events")
            .into_client_request()
            .unwrap();
        let origin = format!("http://127.0.0.1:{PORT}").parse().unwrap();
        request.headers_mut().insert("Origin", origin);
        let (mut socket, _) = tungstenite::client(request, client).unwrap();

        state
            .events
            .publish("stats", &serde_json::json!({ "followers": 3 }));
        let message = socket.read().unwrap();
        assert_eq!(
            serde_json::from_str::<serde_json::Value>(message.to_text().unwrap()).unwrap(),
            serde_json::json!({ "event": "stats", "data": { "followers": 3 } })
        );

        // The server reads between its writes, so further events let it see the close frame.
        socket.close(None).unwrap();
        let is_closed = (0..25).any(|_| {
            state
                .events
                .publish("stats", &serde_json::json!({ "followers": 4 }));
            loop {
                match socket.read() {
                    Ok(_) => {}
                    Err(tungstenite::Error::ConnectionClosed) => return true,
                    Err(tungstenite::Error::Io(error))
                        if matches!(
                            error.kind(),
                            io::ErrorKind::WouldBlock | io::ErrorKind::TimedOut
                        ) =>
                    {
                        return false;
                    }
                    Err(error) => panic!("{error}"),
                }
            }
        });
        assert!(is_closed, "the server should answer the close frame");
        connection.join().unwrap();
    });
}

#[test]
fn switches_the_language_from_the_settings_page_only() {
    let test = test_state("language");
    let lang = test.state.web_root.join("lang");
    fs::create_dir_all(&lang).unwrap();
    fs::write(
        lang.join("de.lang"),
        "language.name = Deutsch
tray.quit = Beenden
",
    )
    .unwrap();
    let origin = format!("http://127.0.0.1:{PORT}");
    let rejected = reply(
        &put(
            "/api/language",
            "http://evil.example",
            "application/json",
            r#"{"language":"de"}"#,
        ),
        &test.state,
    );
    assert_eq!(rejected.status, 403);
    let unknown = reply(
        &put(
            "/api/language",
            &origin,
            "application/json",
            r#"{"language":"xx"}"#,
        ),
        &test.state,
    );
    assert_eq!(unknown.status, 400);
    let switched = reply(
        &put(
            "/api/language",
            &origin,
            "application/json",
            r#"{"language":"DE"}"#,
        ),
        &test.state,
    );
    assert_eq!(switched.status, 200);
    assert_eq!(lock(&test.state.config).language.as_deref(), Some("de"));
    let status: serde_json::Value =
        serde_json::from_slice(&reply(&get("/api/language"), &test.state).body).unwrap();
    assert_eq!(status["code"], "de");
    assert_eq!(status["texts"]["tray.quit"], "Beenden");
    assert!(status["texts"]["tray.open"].is_string());
    let automatic = reply(
        &put(
            "/api/language",
            &origin,
            "application/json",
            r#"{"language":""}"#,
        ),
        &test.state,
    );
    assert_eq!(automatic.status, 200);
    assert_eq!(lock(&test.state.config).language, None);
}

#[test]
fn rejects_foreign_origins_on_every_write_route() {
    let test = test_state("write-routes");
    let routes = [
        ("PUT", "/api/twitch/login"),
        ("PUT", "/api/twitch/logout"),
        ("PUT", "/api/alerts/test"),
        ("PUT", "/api/alerts/control"),
        ("PUT", "/api/language"),
        ("PUT", "/api/update"),
        ("PUT", "/api/tts"),
        ("PUT", "/api/media?name=x.png"),
        ("PUT", "/api/overlays/chatbox/settings"),
        ("PUT", "/api/unknown"),
        ("DELETE", "/api/media/a-1.png"),
        ("POST", "/api/alerts/test"),
    ];
    for (method, path) in routes {
        for origin in ["Origin: https://evil.example\r\n", "Origin: null\r\n", ""] {
            let rejected = request(&format!(
                "{method} {path} HTTP/1.1\r\nHost: 127.0.0.1:{PORT}\r\n{origin}Content-Type: application/json\r\nContent-Length: 2\r\n\r\n{{}}"
            ));
            assert_eq!(
                reply(&rejected, &test.state).status,
                403,
                "{method} {path} {origin}"
            );
        }
    }
}

#[test]
fn client_connections_time_out_when_reading_or_writing_stalls() {
    let listener = std::net::TcpListener::bind((std::net::Ipv4Addr::LOCALHOST, 0)).unwrap();
    let _client = std::net::TcpStream::connect(listener.local_addr().unwrap()).unwrap();
    let (server, _) = listener.accept().unwrap();
    set_timeouts(&server);
    assert_eq!(server.read_timeout().unwrap(), Some(READ_TIMEOUT));
    assert_eq!(server.write_timeout().unwrap(), Some(WRITE_TIMEOUT));
}

fn connected_pair() -> (std::net::TcpStream, std::net::TcpStream) {
    let listener = std::net::TcpListener::bind((std::net::Ipv4Addr::LOCALHOST, 0)).unwrap();
    let client = std::net::TcpStream::connect(listener.local_addr().unwrap()).unwrap();
    let (server, _) = listener.accept().unwrap();
    (client, server)
}

#[test]
fn answers_oversized_requests_with_413_instead_of_a_reset() {
    let test = test_state("oversized");
    let (mut client, server) = connected_pair();
    let body_length = http::MAX_BODY_BYTES * 16;
    let head = format!(
        "PUT /api/alerts/control HTTP/1.1\r\nHost: 127.0.0.1:{PORT}\r\nOrigin: http://127.0.0.1:{PORT}\r\nContent-Type: application/json\r\nContent-Length: {body_length}\r\n\r\n"
    );
    client
        .set_read_timeout(Some(Duration::from_secs(10)))
        .unwrap();
    let state = &test.state;
    // Like a browser, the client only reads the answer after sending the whole body.
    let answer = thread::scope(|scope| {
        scope.spawn(move || handle_connection(&server, state));
        let _ = client.write_all(head.as_bytes());
        let _ = client.write_all(&vec![b' '; body_length]);
        let mut answer = Vec::new();
        client.read_to_end(&mut answer).map(|_| answer)
    });
    let answer = answer.expect("the client should get an answer, not a reset");
    assert!(
        answer.starts_with(b"HTTP/1.1 413 Content Too Large\r\n"),
        "{}",
        String::from_utf8_lossy(&answer)
    );
}

#[test]
fn stops_draining_a_rejected_request_after_its_byte_limit() {
    let (mut client, server) = connected_pair();
    let sender = thread::spawn(move || {
        let chunk = [b'x'; DRAIN_CHUNK_BYTES];
        while client.write_all(&chunk).is_ok() {}
    });
    let started = Instant::now();
    assert_eq!(drain_rejected_request(&server), DRAIN_LIMIT_BYTES);
    assert!(started.elapsed() < DRAIN_TIMEOUT);
    drop(server);
    sender.join().unwrap();
}

#[test]
fn stops_draining_a_rejected_request_after_its_time_limit() {
    let (_client, server) = connected_pair();
    let started = Instant::now();
    assert_eq!(drain_rejected_request(&server), 0);
    let elapsed = started.elapsed();
    assert!(
        elapsed + Duration::from_millis(100) >= DRAIN_TIMEOUT,
        "{elapsed:?}"
    );
    assert!(elapsed < DRAIN_TIMEOUT * 2, "{elapsed:?}");
}

#[test]
fn settings_page_uses_the_same_upload_limit() {
    let source = include_str!("../../../src/settings/media-library.ts");
    let expression = source
        .lines()
        .find_map(|line| line.strip_prefix("export const MAX_UPLOAD_BYTES = "))
        .and_then(|rest| rest.strip_suffix(';'))
        .expect("media-library.ts should export MAX_UPLOAD_BYTES");
    let limit = expression
        .split('*')
        .map(|factor| factor.trim().replace('_', "").parse::<usize>().unwrap())
        .product::<usize>();
    assert_eq!(limit, http::MAX_UPLOAD_BYTES);
}

#[test]
fn turns_the_update_check_off_from_the_settings_page_only() {
    let mut test = test_state("update-check");
    let http = Arc::new(FakeHttp::with(&[(200, "[]")]));
    test.state.update = Arc::new(UpdateChecker::new(http.clone(), &test.root, "0.0.0"));
    let origin = format!("http://127.0.0.1:{PORT}");
    let switch = |origin: &str, body: &str| {
        reply(
            &put("/api/update", origin, "application/json", body),
            &test.state,
        )
    };
    assert_eq!(
        switch("https://evil.example", r#"{"checkForUpdates":false}"#).status,
        403
    );
    assert_eq!(switch(&origin, r#"{"checkForUpdates":"no"}"#).status, 400);

    let turned_off = switch(&origin, r#"{"checkForUpdates":false}"#);
    assert_eq!(turned_off.status, 200);
    let status: serde_json::Value = serde_json::from_slice(&turned_off.body).unwrap();
    assert_eq!(
        (&status["enabled"], &status["available"]),
        (&false.into(), &false.into())
    );
    assert!(!lock(&test.state.config).check_for_updates);
    let (stored, _) = config::load_or_create(&test.state.config_dir).unwrap();
    assert!(!stored.check_for_updates);
    let status: serde_json::Value =
        serde_json::from_slice(&reply(&get("/api/update"), &test.state).body).unwrap();
    assert_eq!(status["enabled"], false);
    assert!(http.requests.lock().unwrap().is_empty());

    let turned_on = switch(&origin, r#"{"checkForUpdates":true}"#);
    let status: serde_json::Value = serde_json::from_slice(&turned_on.body).unwrap();
    assert_eq!(status["enabled"], true);
    assert_eq!(http.requests.lock().unwrap().len(), 1);
}
