use super::{AppState, decode_component, is_local_origin};
use crate::http::{Request, Response};
use crate::media::{self, MediaError};

// Media
pub(super) fn list_media(state: &AppState) -> Response {
    Response::json(
        200,
        &serde_json::Value::Array(media::list(&state.config_dir)),
    )
}

pub(super) fn upload_media(request: &Request, state: &AppState) -> Response {
    if !is_local_origin(request.header("origin"), state.port, "http://") {
        return Response::text(403, "Forbidden");
    }
    let name = query_value(&request.query, "name").unwrap_or_else(|| "file".to_owned());
    match media::store(&state.config_dir, &name, &request.body) {
        Ok(stored) => Response::json(201, &stored),
        Err(MediaError::UnsupportedFormat) => Response::text(
            415,
            "Supported formats: MP3, OGG, WAV, PNG, GIF, WebP, JPEG",
        ),
        Err(error) => {
            eprintln!("Saving media failed: {error}");
            Response::text(500, "Saving the file failed")
        }
    }
}

pub(super) fn query_value(query: &str, key: &str) -> Option<String> {
    query
        .split('&')
        .filter_map(|pair| pair.split_once('='))
        .find(|(name, _)| *name == key)
        .map(|(_, value)| decode_component(&value.replace('+', " ")))
}

pub(super) fn delete_media(request: &Request, state: &AppState, file: &str) -> Response {
    if !is_local_origin(request.header("origin"), state.port, "http://") {
        return Response::text(403, "Forbidden");
    }
    match media::delete(&state.config_dir, file) {
        Ok(()) => Response::new(204, "text/plain; charset=utf-8", ""),
        Err(MediaError::NotFound) => Response::text(404, "Not found"),
        Err(error) => {
            eprintln!("Deleting media failed: {error}");
            Response::text(500, "Deleting the file failed")
        }
    }
}

pub(super) fn serve_media(state: &AppState, file: &str) -> Response {
    match media::read(&state.config_dir, file) {
        Ok((bytes, content_type)) => Response::new(200, content_type, bytes),
        Err(_) => Response::text(404, "Not found"),
    }
}
