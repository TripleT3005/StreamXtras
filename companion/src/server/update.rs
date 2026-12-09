use super::{AppState, lock};
use crate::config;
use crate::http::{Request, Response};

// Update check
pub(super) fn update_status(state: &AppState) -> Response {
    let is_enabled = lock(&state.config).check_for_updates;
    Response::json(200, &state.update.status(is_enabled))
}

pub(super) fn set_update_check(request: &Request, state: &AppState) -> Response {
    let Ok(serde_json::Value::Object(body)) = serde_json::from_slice(&request.body) else {
        return Response::text(400, "Expected a JSON object");
    };
    let Some(is_enabled) = body
        .get("checkForUpdates")
        .and_then(serde_json::Value::as_bool)
    else {
        return Response::text(400, "Expected checkForUpdates as true or false");
    };
    let mut config = lock(&state.config);
    let previous = std::mem::replace(&mut config.check_for_updates, is_enabled);
    if let Err(error) = config::save(&state.config_dir, &config) {
        config.check_for_updates = previous;
        eprintln!("Saving the update check setting failed: {error}");
        return Response::text(500, "Saving the setting failed");
    }
    drop(config);
    Response::json(200, &state.update.status(is_enabled))
}
