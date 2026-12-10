use super::AppState;
use crate::alert_control::AlertAction;
use crate::http::{Request, Response};
use crate::twitch::alerts;

// Alerts
pub(super) fn send_test_alert(request: &Request, state: &AppState) -> Response {
    let body = serde_json::from_slice::<serde_json::Value>(&request.body).unwrap_or_default();
    let kind = body["type"].as_str().unwrap_or_default();
    let user = body["userName"]
        .as_str()
        .map(str::trim)
        .filter(|name| !name.is_empty())
        .map(|name| {
            state.helix.user_by_login(name).unwrap_or_else(|_| {
                serde_json::json!({ "id": "0", "login": name.to_lowercase(), "displayName": name })
            })
        });
    match alerts::test_alert(kind, &body, user.as_ref()) {
        Some(alert) => {
            state.events.publish("alert", &alert);
            Response::json(200, &alert)
        }
        None => Response::text(400, "Unknown alert type"),
    }
}

pub(super) fn control_alerts(request: &Request, state: &AppState) -> Response {
    let body = serde_json::from_slice::<serde_json::Value>(&request.body).unwrap_or_default();
    let Some(action) = body["action"].as_str().and_then(AlertAction::parse) else {
        return Response::text(400, "Unknown action");
    };
    match state.alert_control.apply(action) {
        Ok(status) => Response::json(200, &status),
        Err(error) => Response::json(409, &serde_json::json!({ "error": error })),
    }
}
