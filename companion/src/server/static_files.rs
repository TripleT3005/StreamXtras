use std::fs;
use std::path::{Path, PathBuf};

use crate::http::Response;

// Static files
pub(super) fn serve_static(web_root: &Path, url_path: &str, query: &str) -> Response {
    let Some(path) = resolve_static_path(web_root, url_path) else {
        return Response::text(404, "Not found");
    };
    if path.is_dir() {
        return Response::redirect(&directory_location(url_path, query));
    }
    match fs::read(&path) {
        Ok(content) => Response::new(200, content_type(&path), content),
        Err(_) => Response::text(404, "Not found"),
    }
}

fn directory_location(url_path: &str, query: &str) -> String {
    if query.is_empty() {
        format!("{url_path}/")
    } else {
        format!("{url_path}/?{query}")
    }
}

fn resolve_static_path(web_root: &Path, url_path: &str) -> Option<PathBuf> {
    // Browsers read a redirect to //name/ as the host "name", so empty segments are not served.
    if url_path.contains(['\\', '%', '\0', ':']) || url_path.contains("//") {
        return None;
    }
    let mut path = web_root.to_path_buf();
    for segment in url_path.split('/').filter(|segment| !segment.is_empty()) {
        if segment.starts_with('.') {
            return None;
        }
        path.push(segment);
    }
    if url_path.ends_with('/') {
        path.push("index.html");
    }
    Some(path)
}

fn content_type(path: &Path) -> &'static str {
    match path.extension().and_then(|extension| extension.to_str()) {
        Some("html") => "text/html; charset=utf-8",
        Some("css") => "text/css; charset=utf-8",
        Some("js") => "text/javascript; charset=utf-8",
        Some("json") => "application/json",
        Some("svg") => "image/svg+xml",
        Some("png") => "image/png",
        Some("webp") => "image/webp",
        Some("gif") => "image/gif",
        Some("ico") => "image/x-icon",
        Some("jpg") => "image/jpeg",
        Some("wav") => "audio/wav",
        Some("mp3") => "audio/mpeg",
        Some("ogg") => "audio/ogg",
        Some("mp4") => "video/mp4",
        Some("webm") => "video/webm",
        Some("woff2") => "font/woff2",
        _ => "application/octet-stream",
    }
}
