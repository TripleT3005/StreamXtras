use std::path::PathBuf;

use super::{AppState, lock};
use crate::config;
use crate::http::{Request, Response};
use crate::i18n;

// Language
pub(super) fn language_status(state: &AppState) -> Response {
    let preference = lock(&state.config).language.clone();
    let directories = i18n::directories(&state.web_root, &state.config_dir);
    language_response(preference.as_deref(), &directories)
}

pub(super) fn set_language(request: &Request, state: &AppState) -> Response {
    let Ok(serde_json::Value::Object(body)) = serde_json::from_slice(&request.body) else {
        return Response::text(400, "Expected a JSON object");
    };
    let directories = i18n::directories(&state.web_root, &state.config_dir);
    let language = match body.get("language") {
        None | Some(serde_json::Value::Null) => None,
        Some(serde_json::Value::String(code)) if code.is_empty() => None,
        Some(serde_json::Value::String(code)) => match i18n::find_language(code, &directories) {
            Some(code) => Some(code),
            None => return Response::text(400, "Unknown language"),
        },
        Some(_) => return Response::text(400, "Expected a language code"),
    };
    let mut config = lock(&state.config);
    let previous = std::mem::replace(&mut config.language, language);
    if let Err(error) = config::save(&state.config_dir, &config) {
        config.language = previous;
        eprintln!("Saving the language failed: {error}");
        return Response::text(500, "Saving the language failed");
    }
    let preference = config.language.clone();
    drop(config);
    language_response(preference.as_deref(), &directories)
}

fn language_response(preference: Option<&str>, directories: &[PathBuf]) -> Response {
    match serde_json::to_value(i18n::status(preference, directories)) {
        Ok(status) => Response::json(200, &status),
        Err(_) => Response::text(500, "Reading the languages failed"),
    }
}
