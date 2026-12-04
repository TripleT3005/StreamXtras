use super::{AppState, check_write_request, lock};
use crate::config;
use crate::http::{Request, Response};

// Settings
pub(super) fn get_overlay_settings(state: &AppState, id: &str) -> Response {
    let config = lock(&state.config);
    let settings = config.overlays.get(id).cloned().unwrap_or_default();
    Response::json(200, &serde_json::Value::Object(settings))
}

pub(super) fn put_overlay_settings(request: &Request, state: &AppState, id: &str) -> Response {
    if let Some(rejection) = check_write_request(request, state) {
        return rejection;
    }
    let Ok(serde_json::Value::Object(settings)) = serde_json::from_slice(&request.body) else {
        return Response::text(400, "Expected a JSON object");
    };

    let mut config = lock(&state.config);
    let previous = config.overlays.insert(id.to_owned(), settings.clone());
    if let Err(error) = config::save(&state.config_dir, &config) {
        match previous {
            Some(previous) => config.overlays.insert(id.to_owned(), previous),
            None => config.overlays.remove(id),
        };
        eprintln!("Saving settings failed: {error}");
        return Response::text(500, "Saving settings failed");
    }
    drop(config);

    let settings = serde_json::Value::Object(settings);
    state.events.publish(
        "settings",
        &serde_json::json!({ "overlay": id, "settings": settings }),
    );
    Response::json(200, &settings)
}
