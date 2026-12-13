#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod alert_control;
mod browser;
mod clock;
mod config;
mod dialog;
mod event_loop;
mod events;
mod http;
mod http_client;
mod i18n;
mod icon;
mod instance;
mod media;
mod paths;
mod server;
mod start_error;
mod stats;
mod tray;
mod tts;
mod twitch;
mod update;

use std::error::Error;
use std::io;
use std::net::{Ipv4Addr, SocketAddr, TcpListener};
use std::path::PathBuf;
use std::process::ExitCode;
use std::sync::{Arc, Mutex};

use events::EventBroadcaster;
use http_client::UreqHttp;
use server::AppState;
use twitch::account::TwitchAccount;
use twitch::eventsub::{EVENTSUB_URL, EventSubClient};
use twitch::helix::HelixClient;

// Entry point
fn main() -> ExitCode {
    match run() {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            start_error::report(&*error, &web_root());
            ExitCode::FAILURE
        }
    }
}

fn run() -> Result<(), Box<dyn Error>> {
    let config_dir = paths::config_dir().ok_or(config::ConfigError::NoConfigDirectory)?;
    let (config, is_first_start) = config::load_or_create(&config_dir)?;
    let local_dir = paths::local_dir().unwrap_or_else(|| config_dir.clone());
    if let Err(error) = paths::move_local_files(&config_dir, &local_dir) {
        eprintln!("Moving files to {} failed: {error}", local_dir.display());
    }
    let port = config.port;
    let web_root = web_root();
    let translations = i18n::Translations::load(
        config.language.as_deref(),
        &i18n::directories(&web_root, &config_dir),
    );
    let url = format!("http://127.0.0.1:{port}/");

    let listener = match TcpListener::bind(SocketAddr::from((Ipv4Addr::LOCALHOST, port))) {
        Ok(listener) => listener,
        Err(error) if error.kind() == io::ErrorKind::AddrInUse && instance::is_running(port) => {
            browser::open(&url)?;
            return Ok(());
        }
        Err(error) => return Err(start_error::PortUnavailable { port, error }.into()),
    };
    let events = Arc::new(EventBroadcaster::default());
    let client_id = config
        .twitch_client_id
        .clone()
        .or_else(|| option_env!("TWITCH_CLIENT_ID").map(str::to_owned))
        .filter(|client_id| !client_id.trim().is_empty());
    let http = Arc::new(UreqHttp::new());
    let twitch = TwitchAccount::new(http.clone(), client_id, &local_dir, Arc::clone(&events));
    twitch.start_maintenance();
    let update = Arc::new(update::UpdateChecker::new(
        http.clone(),
        &local_dir,
        env!("CARGO_PKG_VERSION"),
    ));
    let helix = Arc::new(HelixClient::new(http, Arc::clone(&twitch)));
    EventSubClient::new(
        Arc::clone(&twitch),
        Arc::clone(&helix),
        Arc::clone(&events),
        EVENTSUB_URL,
    )
    .start();
    let history = stats::Stats::new(
        &config_dir,
        Arc::clone(&events),
        Arc::clone(&twitch),
        Arc::clone(&helix),
    );
    history.start();
    let alert_control = alert_control::AlertControl::new(Arc::clone(&events));
    alert_control.start();
    let state = Arc::new(AppState {
        port,
        web_root,
        config_dir,
        config: Mutex::new(config),
        events,
        twitch,
        helix,
        stats: history,
        alert_control,
        update,
    });
    server::start(listener, state)?;

    event_loop::init();
    let _tray = tray::create(url.clone(), &translations)?;
    if is_first_start {
        // Server and tray already run, and the tray menu opens the settings too.
        tray::open_settings(&url);
    }
    event_loop::run();
    Ok(())
}

fn web_root() -> PathBuf {
    let executable_dir = std::env::current_exe()
        .ok()
        .and_then(|exe| exe.parent().map(PathBuf::from));
    let bundled = executable_dir.into_iter().flat_map(|directory| {
        [
            directory.join("web"),
            directory.join("..").join("Resources").join("web"),
            directory
                .join("..")
                .join("share")
                .join("streamxtras")
                .join("web"),
        ]
    });
    for directory in bundled {
        if directory.is_dir() {
            return directory;
        }
    }
    development_web_root()
}

#[cfg(debug_assertions)]
fn development_web_root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("..")
        .join("web")
}

#[cfg(not(debug_assertions))]
fn development_web_root() -> PathBuf {
    PathBuf::from("web")
}
