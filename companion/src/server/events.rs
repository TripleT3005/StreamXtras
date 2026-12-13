use std::io::{self, Write};
use std::net::TcpStream;
use std::sync::mpsc::RecvTimeoutError;

use tungstenite::protocol::{Role, WebSocketConfig};
use tungstenite::{Bytes, Message, WebSocket};

use super::{AppState, KEEPALIVE_INTERVAL};
use crate::http;

// Constants
// Pages only send pongs and close frames.
const MAX_INCOMING_MESSAGE_BYTES: usize = 4096;

// Events
pub(super) fn stream_events(mut stream: &TcpStream, state: &AppState) {
    let receiver = state.events.subscribe();
    if http::write_event_stream_head(stream).is_err()
        || stream
            .write_all(b"retry: 2000\n\n")
            .and_then(|()| stream.flush())
            .is_err()
    {
        return;
    }
    loop {
        let message = match receiver.recv_timeout(KEEPALIVE_INTERVAL) {
            Ok(message) => message,
            Err(RecvTimeoutError::Timeout) => ": keepalive\n\n".to_owned(),
            Err(RecvTimeoutError::Disconnected) => return,
        };
        if stream
            .write_all(message.as_bytes())
            .and_then(|()| stream.flush())
            .is_err()
        {
            return;
        }
    }
}

pub(super) fn stream_websocket(stream: &TcpStream, state: &AppState, accept_key: &str) {
    let receiver = state.events.subscribe();
    if http::write_websocket_head(stream, accept_key).is_err() {
        return;
    }
    let config = WebSocketConfig::default()
        .max_message_size(Some(MAX_INCOMING_MESSAGE_BYTES))
        .max_frame_size(Some(MAX_INCOMING_MESSAGE_BYTES));
    let mut socket = WebSocket::from_raw_socket(stream, Role::Server, Some(config));
    loop {
        let message = match receiver.recv_timeout(KEEPALIVE_INTERVAL) {
            Ok(message) => match websocket_text(&message) {
                Some(text) => Message::text(text),
                None => continue,
            },
            Err(RecvTimeoutError::Timeout) => Message::Ping(Bytes::new()),
            Err(RecvTimeoutError::Disconnected) => return,
        };
        if socket.send(message).is_err() || !read_incoming(&mut socket) {
            return;
        }
    }
}

// Reads what the page sent since the last write without waiting for more. Writes stay blocking,
// so a browser source that stops reading still runs into the write timeout.
fn read_incoming(socket: &mut WebSocket<&TcpStream>) -> bool {
    let stream = *socket.get_ref();
    if stream.set_nonblocking(true).is_err() {
        return false;
    }
    let is_open = loop {
        match socket.read() {
            Ok(Message::Close(_)) => break false,
            Ok(_) => {}
            Err(tungstenite::Error::Io(error)) if error.kind() == io::ErrorKind::WouldBlock => {
                break true;
            }
            Err(_) => break false,
        }
    };
    if stream.set_nonblocking(false).is_err() {
        return false;
    }
    if !is_open {
        // Sends the close frame tungstenite queued as the answer.
        let _ = socket.flush();
    }
    is_open
}

// Messages
// The broadcaster formats events for event streams: "event: <name>\ndata: <JSON>\n\n".
fn websocket_text(message: &str) -> Option<String> {
    let (event, data) = message
        .strip_prefix("event: ")?
        .trim_end()
        .split_once("\ndata: ")?;
    let data = serde_json::from_str::<serde_json::Value>(data).ok()?;
    Some(serde_json::json!({ "event": event, "data": data }).to_string())
}

// Tests
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn wraps_broadcast_events_as_json() {
        let text = websocket_text("event: settings\ndata: {\"overlay\":\"chatbox\"}\n\n").unwrap();
        assert_eq!(
            serde_json::from_str::<serde_json::Value>(&text).unwrap(),
            serde_json::json!({ "event": "settings", "data": { "overlay": "chatbox" } })
        );
        assert_eq!(websocket_text(": keepalive\n\n"), None);
        assert_eq!(websocket_text("event: settings\ndata: {broken\n\n"), None);
    }
}
