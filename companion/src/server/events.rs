use std::io::Write;
use std::net::TcpStream;
use std::sync::mpsc::RecvTimeoutError;

use super::{AppState, KEEPALIVE_INTERVAL};
use crate::http;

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
