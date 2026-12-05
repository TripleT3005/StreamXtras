use std::collections::HashMap;
use std::fmt;
use std::sync::{Arc, Mutex, PoisonError};
use std::time::{Duration, Instant};

use serde::Deserialize;
use serde_json::{Map, Value, json};

use super::account::TwitchAccount;
use crate::http_client::{HttpClient, HttpResponse};

// Constants
const API_URL: &str = "https://api.twitch.tv/helix";
const BADGE_CACHE_DURATION: Duration = Duration::from_secs(60 * 60);
const USER_CACHE_DURATION: Duration = Duration::from_secs(6 * 60 * 60);
const MAX_CACHE_ENTRIES: usize = 500;

// Types
#[derive(Debug, PartialEq, Eq)]
pub enum HelixError {
    NotLoggedIn,
    NotFound,
    Failed(String),
}

impl fmt::Display for HelixError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::NotLoggedIn => write!(formatter, "not logged in to Twitch"),
            Self::NotFound => write!(formatter, "not found"),
            Self::Failed(message) => write!(formatter, "Twitch API request failed: {message}"),
        }
    }
}

#[derive(Deserialize)]
struct DataResponse<T> {
    data: Vec<T>,
}

#[derive(Deserialize)]
struct BadgeSet {
    set_id: String,
    versions: Vec<BadgeVersion>,
}

#[derive(Deserialize)]
struct BadgeVersion {
    id: String,
    image_url_2x: String,
    #[serde(default)]
    title: String,
}

#[derive(Deserialize)]
struct User {
    id: String,
    login: String,
    display_name: String,
    profile_image_url: String,
}

#[derive(Deserialize)]
struct Cheermote {
    prefix: String,
}

struct CacheEntry {
    expires_at: Instant,
    value: Value,
}

pub struct HelixClient {
    http: Arc<dyn HttpClient>,
    account: Arc<TwitchAccount>,
    cache: Mutex<HashMap<String, CacheEntry>>,
}

// Client
impl HelixClient {
    pub fn new(http: Arc<dyn HttpClient>, account: Arc<TwitchAccount>) -> Self {
        Self {
            http,
            account,
            cache: Mutex::new(HashMap::new()),
        }
    }

    pub fn global_badges(&self) -> Result<Value, HelixError> {
        self.cached("badges:global", BADGE_CACHE_DURATION, || {
            self.get("/chat/badges/global")
                .and_then(|body| parse_badges(&body))
        })
    }

    pub fn channel_badges(&self, broadcaster_id: &str) -> Result<Value, HelixError> {
        let broadcaster_id = validate_id(broadcaster_id)?;
        self.cached(
            &format!("badges:{broadcaster_id}"),
            BADGE_CACHE_DURATION,
            || {
                self.get(&format!("/chat/badges?broadcaster_id={broadcaster_id}"))
                    .and_then(|body| parse_badges(&body))
            },
        )
    }

    pub fn user(&self, user_id: &str) -> Result<Value, HelixError> {
        let user_id = validate_id(user_id)?;
        self.cached(&format!("user:{user_id}"), USER_CACHE_DURATION, || {
            self.get(&format!("/users?id={user_id}"))
                .and_then(|body| parse_user(&body))
        })
    }

    pub fn cheermote_prefixes(&self, broadcaster_id: &str) -> Result<Vec<String>, HelixError> {
        let broadcaster_id = validate_id(broadcaster_id)?;
        let value = self.cached(
            &format!("cheermotes:{broadcaster_id}"),
            BADGE_CACHE_DURATION,
            || {
                self.get(&format!("/bits/cheermotes?broadcaster_id={broadcaster_id}"))
                    .and_then(|body| parse_cheermote_prefixes(&body))
            },
        )?;
        Ok(value
            .as_array()
            .map(|prefixes| {
                prefixes
                    .iter()
                    .filter_map(|prefix| prefix.as_str().map(str::to_owned))
                    .collect()
            })
            .unwrap_or_default())
    }

    pub fn user_by_login(&self, login: &str) -> Result<Value, HelixError> {
        let login = validate_login(login)?;
        self.cached(&format!("login:{login}"), USER_CACHE_DURATION, || {
            self.get(&format!("/users?login={login}"))
                .and_then(|body| parse_user(&body))
        })
    }

    pub fn followers(&self, broadcaster_id: &str) -> Result<Value, HelixError> {
        let broadcaster_id = validate_id(broadcaster_id)?;
        self.get(&format!(
            "/channels/followers?broadcaster_id={broadcaster_id}&first=20"
        ))
        .and_then(|body| parse_followers(&body))
    }

    pub fn subscriptions(&self, broadcaster_id: &str) -> Result<Value, HelixError> {
        let broadcaster_id = validate_id(broadcaster_id)?;
        self.get(&format!(
            "/subscriptions?broadcaster_id={broadcaster_id}&first=1"
        ))
        .and_then(|body| parse_subscriptions(&body))
    }

    pub fn goals(&self, broadcaster_id: &str) -> Result<Value, HelixError> {
        let broadcaster_id = validate_id(broadcaster_id)?;
        self.get(&format!("/goals?broadcaster_id={broadcaster_id}"))
            .and_then(|body| {
                let response: Value = serde_json::from_str(&body)
                    .map_err(|error| HelixError::Failed(error.to_string()))?;
                Ok(Value::Array(
                    response["data"]
                        .as_array()
                        .map(|goals| goals.iter().filter_map(parse_goal).collect())
                        .unwrap_or_default(),
                ))
            })
    }

    pub fn post(&self, path: &str, body: &str) -> Result<HttpResponse, HelixError> {
        let (response, access_token) = self.request(path, Some(body))?;
        if response.status == 401 {
            self.account.refresh_after_rejection(&access_token);
            return self.request(path, Some(body)).map(|(response, _)| response);
        }
        Ok(response)
    }

    // Requests
    fn get(&self, path: &str) -> Result<String, HelixError> {
        let (response, access_token) = self.request(path, None)?;
        let response = if response.status == 401 {
            self.account.refresh_after_rejection(&access_token);
            self.request(path, None)?.0
        } else {
            response
        };
        match response.status {
            200 => Ok(response.body),
            401 => Err(HelixError::NotLoggedIn),
            status => Err(HelixError::Failed(format!("HTTP {status}"))),
        }
    }

    fn request(
        &self,
        path: &str,
        body: Option<&str>,
    ) -> Result<(HttpResponse, String), HelixError> {
        let (client_id, access_token) =
            self.account.access_token().ok_or(HelixError::NotLoggedIn)?;
        let authorization = format!("Bearer {access_token}");
        let url = format!("{API_URL}{path}");
        let headers = [
            ("Authorization", authorization.as_str()),
            ("Client-Id", client_id.as_str()),
        ];
        match body {
            Some(body) => self.http.post_json(&url, &headers, body),
            None => self.http.get(&url, &headers),
        }
        .map(|response| (response, access_token))
        .map_err(HelixError::Failed)
    }

    // Cache
    fn cached(
        &self,
        key: &str,
        duration: Duration,
        load: impl FnOnce() -> Result<Value, HelixError>,
    ) -> Result<Value, HelixError> {
        if let Some(entry) = self.lock_cache().get(key)
            && entry.expires_at > Instant::now()
        {
            return Ok(entry.value.clone());
        }
        let value = load()?;
        let now = Instant::now();
        store(
            &mut self.lock_cache(),
            key,
            value.clone(),
            now + duration,
            now,
        );
        Ok(value)
    }

    fn lock_cache(&self) -> std::sync::MutexGuard<'_, HashMap<String, CacheEntry>> {
        self.cache.lock().unwrap_or_else(PoisonError::into_inner)
    }
}

// Each entry keeps its own expiry, so a short-lived badge lookup does not evict users that are
// still valid. When the cache is full, expired entries go first, then those expiring soonest.
fn store(
    cache: &mut HashMap<String, CacheEntry>,
    key: &str,
    value: Value,
    expires_at: Instant,
    now: Instant,
) {
    if !cache.contains_key(key) && cache.len() >= MAX_CACHE_ENTRIES {
        cache.retain(|_, entry| entry.expires_at > now);
        while cache.len() >= MAX_CACHE_ENTRIES {
            let Some(soonest) = cache
                .iter()
                .min_by_key(|(_, entry)| entry.expires_at)
                .map(|(key, _)| key.clone())
            else {
                break;
            };
            cache.remove(&soonest);
        }
    }
    cache.insert(key.to_owned(), CacheEntry { expires_at, value });
}

// Parsing
fn validate_id(id: &str) -> Result<&str, HelixError> {
    if !id.is_empty() && id.len() <= 20 && id.bytes().all(|byte| byte.is_ascii_digit()) {
        Ok(id)
    } else {
        Err(HelixError::NotFound)
    }
}

fn validate_login(login: &str) -> Result<String, HelixError> {
    let login = login.trim().to_ascii_lowercase();
    if !login.is_empty()
        && login.len() <= 25
        && login
            .bytes()
            .all(|byte| byte.is_ascii_alphanumeric() || byte == b'_')
    {
        Ok(login)
    } else {
        Err(HelixError::NotFound)
    }
}

fn parse_badges(body: &str) -> Result<Value, HelixError> {
    let response: DataResponse<BadgeSet> =
        serde_json::from_str(body).map_err(|error| HelixError::Failed(error.to_string()))?;
    let sets: Map<String, Value> = response
        .data
        .into_iter()
        .map(|set| {
            let versions: Map<String, Value> = set
                .versions
                .into_iter()
                .map(|version| {
                    (
                        version.id,
                        json!({ "url": version.image_url_2x, "title": version.title }),
                    )
                })
                .collect();
            (set.set_id, Value::Object(versions))
        })
        .collect();
    Ok(Value::Object(sets))
}

fn parse_followers(body: &str) -> Result<Value, HelixError> {
    let response: Value =
        serde_json::from_str(body).map_err(|error| HelixError::Failed(error.to_string()))?;
    let latest: Vec<Value> = response["data"]
        .as_array()
        .map(|followers| {
            followers
                .iter()
                .filter_map(|follower| {
                    Some(json!({
                        "type": "follow",
                        "userName": follower["user_name"].as_str()?,
                        "userLogin": follower["user_login"].as_str()?,
                    }))
                })
                .collect()
        })
        .unwrap_or_default();
    Ok(json!({ "total": response["total"].as_u64(), "latest": latest }))
}

pub fn parse_goal(goal: &Value) -> Option<Value> {
    Some(json!({
        "id": goal["id"].as_str()?,
        "type": goal["type"].as_str()?,
        "description": goal["description"].as_str().unwrap_or_default(),
        "current": goal["current_amount"].as_u64()?,
        "target": goal["target_amount"].as_u64()?,
    }))
}

fn parse_subscriptions(body: &str) -> Result<Value, HelixError> {
    let response: Value =
        serde_json::from_str(body).map_err(|error| HelixError::Failed(error.to_string()))?;
    Ok(json!({ "total": response["total"].as_u64(), "points": response["points"].as_u64() }))
}

fn parse_cheermote_prefixes(body: &str) -> Result<Value, HelixError> {
    let response: DataResponse<Cheermote> =
        serde_json::from_str(body).map_err(|error| HelixError::Failed(error.to_string()))?;
    Ok(response
        .data
        .into_iter()
        .map(|cheermote| Value::String(cheermote.prefix.to_lowercase()))
        .collect())
}

fn parse_user(body: &str) -> Result<Value, HelixError> {
    let response: DataResponse<User> =
        serde_json::from_str(body).map_err(|error| HelixError::Failed(error.to_string()))?;
    let user = response
        .data
        .into_iter()
        .next()
        .ok_or(HelixError::NotFound)?;
    Ok(json!({
        "id": user.id,
        "login": user.login,
        "displayName": user.display_name,
        "profileImageUrl": user.profile_image_url.replace("-300x300.", "-70x70."),
        "largeProfileImageUrl": user.profile_image_url,
    }))
}

// Tests
#[cfg(test)]
mod tests {
    use std::fs;
    use std::path::PathBuf;

    use super::*;
    use crate::events::EventBroadcaster;
    use crate::twitch::auth::tests::FakeHttp;

    #[test]
    fn the_cache_stays_within_its_limit() {
        let now = Instant::now();
        let later = |seconds| now + Duration::from_secs(seconds);
        let mut cache = HashMap::new();
        store(&mut cache, "expired", json!(0), now, now);
        store(&mut cache, "soon", json!(1), later(10), now);
        for index in 2..MAX_CACHE_ENTRIES {
            store(
                &mut cache,
                &format!("user:{index}"),
                json!(index),
                later(3600),
                now,
            );
        }
        assert_eq!(cache.len(), MAX_CACHE_ENTRIES);

        store(&mut cache, "badges", json!("new"), later(60), now);
        assert_eq!(cache.len(), MAX_CACHE_ENTRIES);
        assert!(!cache.contains_key("expired"));
        assert!(cache.contains_key("soon"));

        store(&mut cache, "another", json!("new"), later(60), now);
        assert_eq!(cache.len(), MAX_CACHE_ENTRIES);
        assert!(!cache.contains_key("soon"));
        assert!(cache.contains_key("user:2"));

        store(&mut cache, "user:2", json!("updated"), later(7200), now);
        assert_eq!(cache.len(), MAX_CACHE_ENTRIES);
        assert_eq!(cache["user:2"].value, json!("updated"));
        assert!(cache.contains_key("badges"));
    }

    const GLOBAL_BADGES: &str = r#"{"data":[{"set_id":"moderator","versions":[{"id":"1","image_url_1x":"https://cdn/mod/1","image_url_2x":"https://cdn/mod/2","image_url_4x":"https://cdn/mod/3","title":"Moderator"}]},{"set_id":"subscriber","versions":[{"id":"0","image_url_2x":"https://cdn/sub0/2","title":"Subscriber"},{"id":"12","image_url_2x":"https://cdn/sub12/2","title":"1-Year Subscriber"}]}]}"#;
    const USER: &str = r#"{"data":[{"id":"42","login":"streamer","display_name":"Streamer","type":"","broadcaster_type":"partner","profile_image_url":"https://cdn/user-profile_image-300x300.png"}]}"#;

    struct Fixture {
        directory: PathBuf,
        http: Arc<FakeHttp>,
        client: HelixClient,
    }

    impl Drop for Fixture {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.directory);
        }
    }

    fn fixture(name: &str, logged_in: bool, responses: &[(u16, &str)]) -> Fixture {
        let directory =
            std::env::temp_dir().join(format!("streamxtras-helix-{name}-{}", std::process::id()));
        let _ = fs::remove_dir_all(&directory);
        fs::create_dir_all(&directory).unwrap();
        if logged_in {
            let expires_at = crate::clock::unix_seconds() + 10_000;
            fs::write(
                directory.join("twitch-token.json"),
                format!(
                    r#"{{"clientId":"client","accessToken":"token","refreshToken":"refresh","expiresAt":{expires_at},"login":"streamer","userId":"42","scopes":[]}}"#
                ),
            )
            .unwrap();
        }
        let http = Arc::new(FakeHttp::with(responses));
        let account = TwitchAccount::new(
            http.clone(),
            Some("client".to_owned()),
            &directory,
            Arc::new(EventBroadcaster::default()),
        );
        Fixture {
            client: HelixClient::new(http.clone(), account),
            directory,
            http,
        }
    }

    #[test]
    fn normalizes_and_caches_badges() {
        let fixture = fixture("badges", true, &[(200, GLOBAL_BADGES)]);
        let badges = fixture.client.global_badges().unwrap();
        assert_eq!(badges["moderator"]["1"]["url"], "https://cdn/mod/2");
        assert_eq!(badges["subscriber"]["12"]["title"], "1-Year Subscriber");
        assert_eq!(fixture.client.global_badges().unwrap(), badges);
        let requests = fixture.http.requests.lock().unwrap();
        assert_eq!(requests.len(), 1);
        assert_eq!(
            requests[0],
            "GET https://api.twitch.tv/helix/chat/badges/global Authorization: Bearer token; Client-Id: client"
        );
    }

    #[test]
    fn loads_channel_badges_and_users() {
        let fixture = fixture(
            "channel",
            true,
            &[(200, GLOBAL_BADGES), (200, USER), (200, USER)],
        );
        assert!(fixture.client.channel_badges("1337").unwrap()["moderator"].is_object());
        let user = fixture.client.user("42").unwrap();
        assert_eq!(user["displayName"], "Streamer");
        assert_eq!(
            user["profileImageUrl"],
            "https://cdn/user-profile_image-70x70.png"
        );
        assert_eq!(
            fixture.client.user_by_login(" Streamer ").unwrap()["largeProfileImageUrl"],
            "https://cdn/user-profile_image-300x300.png"
        );
        let requests = fixture.http.requests.lock().unwrap();
        assert!(requests[0].contains("/chat/badges?broadcaster_id=1337"));
        assert!(requests[1].contains("/users?id=42"));
        assert!(requests[2].contains("/users?login=streamer"));
    }

    #[test]
    fn loads_follower_and_subscription_counts() {
        let fixture = fixture(
            "counts",
            true,
            &[
                (
                    200,
                    r#"{"total":120,"data":[{"user_id":"7","user_login":"fan","user_name":"Fan","followed_at":"x"},{"user_id":"8"}]}"#,
                ),
                (200, r#"{"total":4,"points":5,"data":[]}"#),
            ],
        );
        assert_eq!(
            fixture.client.followers("42").unwrap(),
            json!({ "total": 120, "latest": [{ "type": "follow", "userName": "Fan", "userLogin": "fan" }] })
        );
        assert_eq!(
            fixture.client.subscriptions("42").unwrap(),
            json!({ "total": 4, "points": 5 })
        );
        let requests = fixture.http.requests.lock().unwrap();
        assert!(requests[0].contains("/channels/followers?broadcaster_id=42&first=20"));
        assert!(requests[1].contains("/subscriptions?broadcaster_id=42&first=1"));
    }

    #[test]
    fn rejects_invalid_ids_without_requests() {
        let fixture = fixture("ids", true, &[]);
        assert_eq!(
            fixture.client.channel_badges("12&x=1"),
            Err(HelixError::NotFound)
        );
        assert_eq!(fixture.client.user(""), Err(HelixError::NotFound));
        assert_eq!(
            fixture.client.user_by_login("a&id=1"),
            Err(HelixError::NotFound)
        );
        assert!(fixture.http.requests.lock().unwrap().is_empty());
    }

    #[test]
    fn requires_a_login() {
        let fixture = fixture("logged-out", false, &[]);
        assert_eq!(fixture.client.global_badges(), Err(HelixError::NotLoggedIn));
    }

    #[test]
    fn refreshes_the_token_once_when_twitch_rejects_it() {
        let fixture = fixture(
            "unauthorized",
            true,
            &[
                (401, r#"{"error":"Unauthorized","status":401}"#),
                (
                    200,
                    r#"{"access_token":"new","refresh_token":"new-refresh","expires_in":14000,"scope":[]}"#,
                ),
                (200, GLOBAL_BADGES),
            ],
        );
        assert!(fixture.client.global_badges().is_ok());
        let requests = fixture.http.requests.lock().unwrap();
        assert!(requests[1].contains("grant_type=refresh_token"));
        assert!(requests[2].contains("Authorization: Bearer new"));
    }

    #[test]
    fn reports_unknown_users() {
        let fixture = fixture("unknown", true, &[(200, r#"{"data":[]}"#)]);
        assert_eq!(fixture.client.user("7"), Err(HelixError::NotFound));
    }
}
