use super::{AppState, decode_component};
use crate::http::Response;
use crate::twitch::account::AuthStatus;
use crate::twitch::helix::HelixError;

// Twitch
pub(super) fn twitch_data(state: &AppState, path: &str) -> Response {
    let resource = path.strip_prefix("/api/twitch/").unwrap_or_default();
    let result = if resource == "badges/global" {
        state.helix.global_badges()
    } else if let Some(id) = resource.strip_prefix("badges/channel/") {
        state.helix.channel_badges(id)
    } else if let Some(login) = resource.strip_prefix("logins/") {
        state.helix.user_by_login(&decode_component(login))
    } else if let Some(id) = resource.strip_prefix("users/") {
        state.helix.user(id)
    } else {
        return Response::text(404, "Not found");
    };
    match result {
        Ok(value) => Response::json(200, &value),
        Err(HelixError::NotLoggedIn) => {
            Response::json(503, &serde_json::json!({ "error": "notLoggedIn" }))
        }
        Err(HelixError::NotFound) => {
            Response::json(404, &serde_json::json!({ "error": "notFound" }))
        }
        Err(error) => {
            eprintln!("{error}");
            Response::json(502, &serde_json::json!({ "error": "failed" }))
        }
    }
}

pub(super) fn twitch_status(status: &AuthStatus) -> Response {
    Response::json(200, &serde_json::to_value(status).unwrap_or_default())
}
