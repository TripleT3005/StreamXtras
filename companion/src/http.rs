use std::collections::HashMap;
use std::fmt::{self, Write as _};
use std::io::{self, Read, Write};

// Constants
const MAX_HEAD_BYTES: usize = 16 * 1024;
const MAX_HEADERS: usize = 64;
const READ_CHUNK_BYTES: usize = 4096;
// A second Host, Origin or Content-Length could slip past the origin check or the size limit.
const SINGLE_HEADERS: [&str; 4] = ["host", "content-length", "content-type", "origin"];
pub const MAX_BODY_BYTES: usize = 64 * 1024;
pub const MAX_UPLOAD_BYTES: usize = 50 * 1024 * 1024;

// Types
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Method {
    Get,
    Put,
    Delete,
    Other,
}

#[derive(Debug)]
pub struct Request {
    pub method: Method,
    pub path: String,
    pub query: String,
    headers: HashMap<String, String>,
    pub body: Vec<u8>,
}

impl Request {
    pub fn header(&self, name: &str) -> Option<&str> {
        self.headers
            .get(&name.to_ascii_lowercase())
            .map(String::as_str)
    }
}

#[derive(Debug)]
pub enum ParseError {
    Io(io::Error),
    Malformed,
    TooLarge,
}

impl fmt::Display for ParseError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Io(error) => write!(formatter, "{error}"),
            Self::Malformed => write!(formatter, "malformed request"),
            Self::TooLarge => write!(formatter, "request too large"),
        }
    }
}

#[derive(Debug, PartialEq, Eq)]
pub struct Response {
    pub status: u16,
    pub content_type: &'static str,
    pub headers: Vec<(&'static str, String)>,
    pub body: Vec<u8>,
}

impl Response {
    pub fn new(status: u16, content_type: &'static str, body: impl Into<Vec<u8>>) -> Self {
        Self {
            status,
            content_type,
            headers: Vec::new(),
            body: body.into(),
        }
    }

    pub fn redirect(location: &str) -> Self {
        let mut response = Self::text(302, "Found");
        response.headers.push(("Location", location.to_owned()));
        response
    }

    pub fn text(status: u16, body: &str) -> Self {
        Self::new(status, "text/plain; charset=utf-8", body)
    }

    pub fn json(status: u16, value: &serde_json::Value) -> Self {
        Self::new(status, "application/json", value.to_string())
    }
}

// Parsing
pub fn read_request(
    stream: impl Read,
    body_limit: impl Fn(Method, &str) -> usize,
) -> Result<Request, ParseError> {
    let mut stream = stream.take((MAX_HEAD_BYTES + MAX_UPLOAD_BYTES) as u64);
    let mut buffer = Vec::with_capacity(READ_CHUNK_BYTES);
    let mut chunk = [0; READ_CHUNK_BYTES];
    let (head, head_length) = loop {
        let read = stream.read(&mut chunk).map_err(ParseError::Io)?;
        if read == 0 {
            return Err(ParseError::Malformed);
        }
        buffer.extend_from_slice(&chunk[..read]);
        if let Some(parsed) = parse_head(&buffer)? {
            break parsed;
        }
        if buffer.len() >= MAX_HEAD_BYTES {
            return Err(ParseError::TooLarge);
        }
    };
    if head_length > MAX_HEAD_BYTES {
        return Err(ParseError::TooLarge);
    }

    let content_length = match head.headers.get("content-length") {
        Some(value) => value.parse::<usize>().map_err(|_| ParseError::Malformed)?,
        None => 0,
    };
    if content_length > body_limit(head.method, &head.path).min(MAX_UPLOAD_BYTES) {
        return Err(ParseError::TooLarge);
    }
    let mut body = buffer.split_off(head_length);
    body.truncate(content_length);
    let received = body.len();
    body.resize(content_length, 0);
    stream
        .read_exact(&mut body[received..])
        .map_err(ParseError::Io)?;

    Ok(Request {
        method: head.method,
        path: head.path,
        query: head.query,
        headers: head.headers,
        body,
    })
}

struct Head {
    method: Method,
    path: String,
    query: String,
    headers: HashMap<String, String>,
}

fn parse_head(buffer: &[u8]) -> Result<Option<(Head, usize)>, ParseError> {
    let mut header_slots = [httparse::EMPTY_HEADER; MAX_HEADERS];
    let mut request = httparse::Request::new(&mut header_slots);
    let head_length = match request.parse(buffer) {
        Ok(httparse::Status::Complete(length)) => length,
        Ok(httparse::Status::Partial) => return Ok(None),
        Err(httparse::Error::TooManyHeaders) => return Err(ParseError::TooLarge),
        Err(_) => return Err(ParseError::Malformed),
    };
    let target = request.path.ok_or(ParseError::Malformed)?;
    if !target.starts_with('/') {
        return Err(ParseError::Malformed);
    }
    let mut headers = HashMap::new();
    for header in request.headers.iter() {
        let name = header.name.to_ascii_lowercase();
        let value = std::str::from_utf8(header.value)
            .map_err(|_| ParseError::Malformed)?
            .trim()
            .to_owned();
        // Chunked bodies are not supported; reading them as raw bytes would mix up requests.
        if name == "transfer-encoding"
            || (headers.insert(name.clone(), value).is_some()
                && SINGLE_HEADERS.contains(&name.as_str()))
        {
            return Err(ParseError::Malformed);
        }
    }
    let (path, query) = target.split_once('?').unwrap_or((target, ""));
    let method = match request.method {
        Some("GET") => Method::Get,
        Some("PUT") => Method::Put,
        Some("DELETE") => Method::Delete,
        _ => Method::Other,
    };
    let head = Head {
        method,
        path: path.to_owned(),
        query: query.to_owned(),
        headers,
    };
    Ok(Some((head, head_length)))
}

// Writing
pub fn write_response(mut stream: impl Write, response: &Response) -> io::Result<()> {
    let extra_headers =
        response
            .headers
            .iter()
            .fold(String::new(), |mut headers, (name, value)| {
                let _ = write!(headers, "{name}: {value}\r\n");
                headers
            });
    let head = format!(
        "HTTP/1.1 {} {}\r\nContent-Type: {}\r\nContent-Length: {}\r\n{extra_headers}{}\r\n",
        response.status,
        reason(response.status),
        response.content_type,
        response.body.len(),
        common_headers(),
    );
    stream.write_all(head.as_bytes())?;
    stream.write_all(&response.body)?;
    stream.flush()
}

pub fn write_event_stream_head(mut stream: impl Write) -> io::Result<()> {
    let head = format!(
        "HTTP/1.1 200 OK\r\nContent-Type: text/event-stream\r\n{}\r\n",
        common_headers()
    );
    stream.write_all(head.as_bytes())?;
    stream.flush()
}

pub fn write_websocket_head(mut stream: impl Write, accept_key: &str) -> io::Result<()> {
    let head = format!(
        "HTTP/1.1 101 Switching Protocols\r\nUpgrade: websocket\r\nConnection: Upgrade\r\nSec-WebSocket-Accept: {accept_key}\r\n\r\n"
    );
    stream.write_all(head.as_bytes())?;
    stream.flush()
}

fn common_headers() -> &'static str {
    "Cache-Control: no-store\r\n\
     X-Content-Type-Options: nosniff\r\n\
     Referrer-Policy: no-referrer\r\n\
     Content-Security-Policy: script-src 'self'; object-src 'none'; base-uri 'none'; frame-ancestors 'self'\r\n\
     Connection: close\r\n"
}

fn reason(status: u16) -> &'static str {
    match status {
        200 => "OK",
        201 => "Created",
        204 => "No Content",
        302 => "Found",
        400 => "Bad Request",
        403 => "Forbidden",
        404 => "Not Found",
        405 => "Method Not Allowed",
        409 => "Conflict",
        413 => "Content Too Large",
        415 => "Unsupported Media Type",
        421 => "Misdirected Request",
        500 => "Internal Server Error",
        502 => "Bad Gateway",
        503 => "Service Unavailable",
        _ => match status / 100 {
            1 => "Informational",
            2 => "Success",
            3 => "Redirection",
            4 => "Client Error",
            _ => "Server Error",
        },
    }
}

// Tests
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_request_line_headers_and_body() {
        let raw = b"PUT /api/x?a=1 HTTP/1.1\r\nHost: 127.0.0.1:1\r\nContent-Length: 4\r\nX-Test:  value \r\n\r\nbody";
        let request = read_request(&raw[..], |_, _| MAX_BODY_BYTES).unwrap();
        assert_eq!(request.method, Method::Put);
        assert_eq!(request.path, "/api/x");
        assert_eq!(request.header("HOST"), Some("127.0.0.1:1"));
        assert_eq!(request.header("x-test"), Some("value"));
        assert_eq!(request.body, b"body");
    }

    #[test]
    fn applies_the_body_limit_per_method_and_path_and_parses_delete() {
        let limit = |method: Method, path: &str| {
            if method == Method::Put && path == "/api/media" {
                MAX_UPLOAD_BYTES
            } else {
                MAX_BODY_BYTES
            }
        };
        let mut raw = format!(
            "PUT /api/media?name=a.png HTTP/1.1\r\nContent-Length: {}\r\n\r\n",
            MAX_BODY_BYTES + 1
        )
        .into_bytes();
        raw.resize(raw.len() + MAX_BODY_BYTES + 1, b'x');
        let request = read_request(raw.as_slice(), limit).unwrap();
        assert_eq!(
            (request.path.as_str(), request.query.as_str()),
            ("/api/media", "name=a.png")
        );
        let other = format!(
            "PUT /api/other HTTP/1.1\r\nContent-Length: {}\r\n\r\n",
            MAX_BODY_BYTES + 1
        );
        assert!(matches!(
            read_request(other.as_bytes(), limit),
            Err(ParseError::TooLarge)
        ));
        let post = format!(
            "POST /api/media HTTP/1.1\r\nContent-Length: {}\r\n\r\n",
            MAX_BODY_BYTES + 1
        );
        assert!(matches!(
            read_request(post.as_bytes(), limit),
            Err(ParseError::TooLarge)
        ));
        let delete = read_request(&b"DELETE /api/media/a.png HTTP/1.1\r\n\r\n"[..], limit).unwrap();
        assert_eq!(delete.method, Method::Delete);
    }

    #[test]
    fn accepts_bare_line_feeds() {
        let request =
            read_request(&b"GET / HTTP/1.0\nHost: a\n\n"[..], |_, _| MAX_BODY_BYTES).unwrap();
        assert_eq!(request.method, Method::Get);
        assert_eq!(request.header("host"), Some("a"));
    }

    #[test]
    fn rejects_malformed_requests() {
        for raw in [
            &b"GET\r\n\r\n"[..],
            b"GET / HTTP/2\r\n\r\n",
            b"GET relative HTTP/1.1\r\n\r\n",
            b"GET / HTTP/1.1\r\nNoColon\r\n\r\n",
            b"GET / HTTP/1.1\r\nHost: a\r\n",
            b"PUT / HTTP/1.1\r\nContent-Length: x\r\n\r\n",
        ] {
            assert!(
                matches!(
                    read_request(raw, |_, _| MAX_BODY_BYTES),
                    Err(ParseError::Malformed)
                ),
                "{raw:?}"
            );
        }
    }

    #[test]
    fn rejects_oversized_requests() {
        let long_header = format!(
            "GET / HTTP/1.1\r\nX: {}\r\n\r\n",
            "a".repeat(MAX_HEAD_BYTES)
        );
        assert!(matches!(
            read_request(long_header.as_bytes(), |_, _| MAX_BODY_BYTES),
            Err(ParseError::TooLarge)
        ));
        let big_body = format!(
            "PUT / HTTP/1.1\r\nContent-Length: {}\r\n\r\n",
            MAX_BODY_BYTES + 1
        );
        assert!(matches!(
            read_request(big_body.as_bytes(), |_, _| MAX_BODY_BYTES),
            Err(ParseError::TooLarge)
        ));
    }

    #[test]
    fn rejects_repeated_security_headers_and_chunked_bodies() {
        for raw in [
            &b"GET / HTTP/1.1\r\nHost: 127.0.0.1:1\r\nHost: evil.example\r\n\r\n"[..],
            b"GET / HTTP/1.1\r\nOrigin: http://127.0.0.1:1\r\nOrigin: http://evil.example\r\n\r\n",
            b"PUT / HTTP/1.1\r\nContent-Length: 1\r\nContent-Length: 2\r\n\r\nab",
            b"PUT / HTTP/1.1\r\nTransfer-Encoding: chunked\r\n\r\n1\r\na\r\n0\r\n\r\n",
            b"GET / HTTP/1.1\r\nX: \xff\r\n\r\n",
        ] {
            assert!(
                matches!(
                    read_request(raw, |_, _| MAX_BODY_BYTES),
                    Err(ParseError::Malformed)
                ),
                "{raw:?}"
            );
        }
        let repeated = read_request(
            &b"GET / HTTP/1.1\r\nAccept: a\r\nAccept: b\r\n\r\n"[..],
            |_, _| MAX_BODY_BYTES,
        )
        .unwrap();
        assert_eq!(repeated.header("accept"), Some("b"));
    }

    #[test]
    fn rejects_too_many_headers() {
        let raw = format!(
            "GET / HTTP/1.1\r\n{}\r\n",
            "X: a\r\n".repeat(MAX_HEADERS + 1)
        );
        assert!(matches!(
            read_request(raw.as_bytes(), |_, _| MAX_BODY_BYTES),
            Err(ParseError::TooLarge)
        ));
    }

    #[test]
    fn reads_requests_that_arrive_in_pieces() {
        struct OneByte<'a>(&'a [u8]);
        impl Read for OneByte<'_> {
            fn read(&mut self, buffer: &mut [u8]) -> io::Result<usize> {
                let Some((first, rest)) = self.0.split_first() else {
                    return Ok(0);
                };
                buffer[0] = *first;
                self.0 = rest;
                Ok(1)
            }
        }
        let raw = b"PUT /api/x HTTP/1.1\r\nContent-Length: 4\r\n\r\nbody";
        let request = read_request(OneByte(raw), |_, _| MAX_BODY_BYTES).unwrap();
        assert_eq!(request.body, b"body");
        let truncated = b"PUT /api/x HTTP/1.1\r\nContent-Length: 9\r\n\r\nbody";
        assert!(matches!(
            read_request(OneByte(truncated), |_, _| MAX_BODY_BYTES),
            Err(ParseError::Io(_))
        ));
    }

    #[test]
    fn writes_response_with_security_headers() {
        let mut output = Vec::new();
        write_response(&mut output, &Response::text(404, "Not found")).unwrap();
        let text = String::from_utf8(output).unwrap();
        assert!(text.starts_with("HTTP/1.1 404 Not Found\r\n"));
        assert!(text.contains("Content-Length: 9\r\n"));
        assert!(text.contains("X-Content-Type-Options: nosniff\r\n"));
        assert!(text.contains(
            "Content-Security-Policy: script-src 'self'; object-src 'none'; base-uri 'none'; frame-ancestors 'self'\r\n"
        ));
        assert!(text.ends_with("\r\n\r\nNot found"));
    }

    #[test]
    fn names_every_status_by_its_class() {
        assert_eq!(reason(409), "Conflict");
        assert_eq!(reason(500), "Internal Server Error");
        assert_eq!(reason(429), "Client Error");
        assert_eq!(reason(504), "Server Error");
    }
}
