use serde_json::{Value, json};

use super::helix::parse_goal;

// Constants
const ANONYMOUS_NAME: &str = "Anonymous";
pub const ALERT_TYPES: [&str; 5] = ["follow", "sub", "gift", "cheer", "raid"];

// Alerts
pub fn alert_from_event(subscription_type: &str, event: &Value) -> Option<Value> {
    match subscription_type {
        "channel.follow" => user_alert("follow", event, "user", None),
        "channel.chat.notification" => notification_alert(event),
        "channel.cheer" => {
            let mut alert = user_alert("cheer", event, "user", event["bits"].as_u64())?;
            alert["message"] = json!(event["message"].as_str().unwrap_or_default());
            Some(alert)
        }
        "channel.raid" => user_alert(
            "raid",
            event,
            "from_broadcaster_user",
            event["viewers"].as_u64(),
        ),
        _ => None,
    }
}

pub fn goal_event(subscription_type: &str, event: &Value) -> Option<Value> {
    let action = subscription_type.strip_prefix("channel.goal.")?;
    Some(json!({ "action": action, "goal": parse_goal(event)? }))
}

fn notification_alert(event: &Value) -> Option<Value> {
    let (kind, details, amount) = match event["notice_type"].as_str()? {
        "sub" => ("sub", &event["sub"], Some(1)),
        "resub" => (
            "sub",
            &event["resub"],
            event["resub"]["cumulative_months"].as_u64(),
        ),
        "sub_gift" if event["sub_gift"]["community_gift_id"].is_null() => {
            ("gift", &event["sub_gift"], Some(1))
        }
        "community_sub_gift" => (
            "gift",
            &event["community_sub_gift"],
            event["community_sub_gift"]["total"].as_u64(),
        ),
        _ => return None,
    };
    let mut alert = user_alert(kind, event, "chatter_user", amount)?;
    alert["tier"] = json!(tier(details));
    alert["message"] = json!(event["message"]["text"].as_str().unwrap_or_default());
    Some(alert)
}

fn tier(details: &Value) -> &'static str {
    if details["is_prime"].as_bool() == Some(true) {
        return "prime";
    }
    match details["sub_tier"].as_str() {
        Some("2000") => "2",
        Some("3000") => "3",
        _ => "1",
    }
}

pub fn strip_cheermotes(text: &str, prefixes: &[String]) -> String {
    text.split_whitespace()
        .filter(|word| {
            let word = word.to_lowercase();
            !prefixes.iter().any(|prefix| {
                word.strip_prefix(prefix.as_str()).is_some_and(|rest| {
                    !rest.is_empty() && rest.bytes().all(|byte| byte.is_ascii_digit())
                })
            })
        })
        .collect::<Vec<_>>()
        .join(" ")
}

fn user_alert(kind: &str, event: &Value, prefix: &str, amount: Option<u64>) -> Option<Value> {
    let field = |name: &str| event[format!("{prefix}_{name}")].as_str();
    let is_anonymous = event["is_anonymous"].as_bool() == Some(true)
        || event["chatter_is_anonymous"].as_bool() == Some(true);
    let (id, login, name) = if is_anonymous {
        ("", "", ANONYMOUS_NAME)
    } else {
        (field("id")?, field("login")?, field("name")?)
    };
    let mut alert = json!({
        "type": kind,
        "userId": id,
        "userLogin": login,
        "userName": name,
        "test": false,
    });
    if let Some(amount) = amount {
        alert["amount"] = json!(amount);
    }
    Some(alert)
}

pub fn test_alert(kind: &str, options: &Value, user: Option<&Value>) -> Option<Value> {
    if !ALERT_TYPES.contains(&kind) {
        return None;
    }
    let text = |key: &str, fallback: &str| {
        user.and_then(|user| user[key].as_str())
            .unwrap_or(fallback)
            .to_owned()
    };
    let mut alert = json!({
        "type": kind,
        "userId": text("id", "0"),
        "userLogin": text("login", "streamxtras"),
        "userName": text("displayName", "StreamXtras"),
        "test": true,
    });
    if kind != "follow" {
        alert["amount"] =
            json!(
                options["amount"]
                    .as_u64()
                    .unwrap_or(if kind == "cheer" { 100 } else { 5 })
            );
    }
    if kind == "sub" || kind == "gift" {
        let tier = options["tier"]
            .as_str()
            .filter(|tier| matches!(*tier, "prime" | "2" | "3"))
            .unwrap_or("1");
        alert["tier"] = json!(tier);
    }
    if let Some(message) = options["message"].as_str() {
        alert["message"] = json!(message);
    }
    add_avatar(&mut alert, user);
    Some(alert)
}

pub fn add_avatar(alert: &mut Value, user: Option<&Value>) {
    if let Some(url) = user.and_then(|user| user["largeProfileImageUrl"].as_str()) {
        alert["avatarUrl"] = json!(url);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn builds_follow_alerts() {
        let event = json!({ "user_id": "7", "user_login": "newfollower", "user_name": "NewFollower", "broadcaster_user_id": "42" });
        assert_eq!(
            alert_from_event("channel.follow", &event).unwrap(),
            json!({ "type": "follow", "userId": "7", "userLogin": "newfollower", "userName": "NewFollower", "test": false })
        );
        assert_eq!(
            alert_from_event("channel.follow", &json!({ "user_id": "7" })),
            None
        );
        assert_eq!(alert_from_event("channel.unknown", &event), None);
    }

    fn notification(notice_type: &str, details: &Value, message: &str) -> Value {
        json!({
            "chatter_user_id": "7",
            "chatter_user_login": "viewer",
            "chatter_user_name": "Viewer",
            "chatter_is_anonymous": false,
            "notice_type": notice_type,
            (notice_type): details,
            "message": { "text": message },
        })
    }

    #[test]
    fn builds_sub_and_gift_alerts_from_chat_notifications() {
        let sub = alert_from_event(
            "channel.chat.notification",
            &notification("sub", &json!({ "sub_tier": "2000", "is_prime": false }), ""),
        )
        .unwrap();
        assert_eq!(
            sub,
            json!({ "type": "sub", "userId": "7", "userLogin": "viewer", "userName": "Viewer", "amount": 1, "tier": "2", "message": "", "test": false })
        );

        let resub = alert_from_event(
            "channel.chat.notification",
            &notification(
                "resub",
                &json!({ "cumulative_months": 14, "sub_tier": "1000", "is_prime": true }),
                "Still here!",
            ),
        )
        .unwrap();
        assert_eq!(
            (&resub["amount"], &resub["tier"], &resub["message"]),
            (&json!(14), &json!("prime"), &json!("Still here!"))
        );

        let bomb = alert_from_event(
            "channel.chat.notification",
            &notification(
                "community_sub_gift",
                &json!({ "total": 5, "sub_tier": "3000" }),
                "",
            ),
        )
        .unwrap();
        assert_eq!(
            (&bomb["type"], &bomb["amount"], &bomb["tier"]),
            (&json!("gift"), &json!(5), &json!("3"))
        );

        let single = notification(
            "sub_gift",
            &json!({ "sub_tier": "1000", "community_gift_id": null }),
            "",
        );
        assert_eq!(
            alert_from_event("channel.chat.notification", &single).unwrap()["amount"],
            1
        );
        let part_of_bomb = notification(
            "sub_gift",
            &json!({ "sub_tier": "1000", "community_gift_id": "abc" }),
            "",
        );
        assert_eq!(
            alert_from_event("channel.chat.notification", &part_of_bomb),
            None
        );
        assert_eq!(
            alert_from_event(
                "channel.chat.notification",
                &notification("shared_chat_sub", &json!({}), "")
            ),
            None
        );

        let mut anonymous = notification("community_sub_gift", &json!({ "total": 10 }), "");
        anonymous["chatter_is_anonymous"] = json!(true);
        assert_eq!(
            alert_from_event("channel.chat.notification", &anonymous).unwrap()["userName"],
            "Anonymous"
        );
    }

    #[test]
    fn builds_cheer_and_raid_alerts() {
        let cheer = alert_from_event(
            "channel.cheer",
            &json!({ "user_id": "7", "user_login": "viewer", "user_name": "Viewer", "bits": 67, "message": "Cheer67 hi" }),
        )
        .unwrap();
        assert_eq!(
            (&cheer["amount"], &cheer["message"]),
            (&json!(67), &json!("Cheer67 hi"))
        );

        let anonymous = alert_from_event(
            "channel.cheer",
            &json!({ "is_anonymous": true, "user_id": null, "bits": 500 }),
        )
        .unwrap();
        assert_eq!(
            (&anonymous["userName"], &anonymous["userId"]),
            (&json!("Anonymous"), &json!(""))
        );

        let raid = alert_from_event(
            "channel.raid",
            &json!({ "from_broadcaster_user_id": "9", "from_broadcaster_user_login": "friend", "from_broadcaster_user_name": "Friend", "viewers": 12 }),
        )
        .unwrap();
        assert_eq!(
            raid,
            json!({ "type": "raid", "userId": "9", "userLogin": "friend", "userName": "Friend", "amount": 12, "test": false })
        );
    }

    #[test]
    fn strips_cheermotes_from_messages() {
        let prefixes = vec!["cheer".to_owned(), "biblethump".to_owned()];
        assert_eq!(
            strip_cheermotes(
                "Cheer100 great  stream BibleThump5 cheer cheers2you",
                &prefixes
            ),
            "great stream cheer cheers2you"
        );
    }

    #[test]
    fn builds_twitch_goal_events() {
        let event = json!({ "id": "g1", "type": "follower", "description": "Road to 500", "current_amount": 420, "target_amount": 500 });
        assert_eq!(
            goal_event("channel.goal.progress", &event),
            Some(
                json!({ "action": "progress", "goal": { "id": "g1", "type": "follower", "description": "Road to 500", "current": 420, "target": 500 } })
            )
        );
        assert_eq!(goal_event("channel.follow", &event), None);
        assert_eq!(goal_event("channel.goal.end", &json!({ "id": "g1" })), None);
    }

    #[test]
    fn builds_test_alerts() {
        let none = json!({});
        assert_eq!(test_alert("follow", &none, None).unwrap()["test"], true);
        assert!(
            test_alert("follow", &json!({ "amount": 3 }), None)
                .unwrap()
                .get("amount")
                .is_none()
        );
        assert_eq!(test_alert("cheer", &none, None).unwrap()["amount"], 100);
        assert_eq!(
            test_alert("gift", &json!({ "amount": 67 }), None).unwrap()["amount"],
            67
        );
        assert_eq!(test_alert("host", &none, None), None);

        let sub = test_alert("sub", &json!({ "tier": "prime", "message": "Hello" }), None).unwrap();
        assert_eq!(
            (&sub["tier"], &sub["message"]),
            (&json!("prime"), &json!("Hello"))
        );
        assert_eq!(
            test_alert("sub", &json!({ "tier": "9" }), None).unwrap()["tier"],
            "1"
        );
        assert!(
            test_alert("raid", &none, None)
                .unwrap()
                .get("tier")
                .is_none()
        );

        let friend = json!({ "id": "9", "login": "friend", "displayName": "Friend", "largeProfileImageUrl": "https://cdn/friend.png" });
        let raid = test_alert("raid", &none, Some(&friend)).unwrap();
        assert_eq!(raid["userName"], "Friend");
        assert_eq!(raid["avatarUrl"], "https://cdn/friend.png");
        assert!(
            test_alert("sub", &none, None)
                .unwrap()
                .get("avatarUrl")
                .is_none()
        );
    }
}
