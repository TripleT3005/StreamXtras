use std::collections::BTreeMap;
use std::fmt;
use std::fs::{self, OpenOptions};
use std::io::{self, Write};
use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};

// Constants
const CONFIG_FILE: &str = "config.json";
pub const DEFAULT_PORT: u16 = 47_820;

// Types
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct Config {
    pub port: u16,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub twitch_client_id: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub language: Option<String>,
    pub check_for_updates: bool,
    pub overlays: BTreeMap<String, serde_json::Map<String, serde_json::Value>>,
}

impl Default for Config {
    fn default() -> Self {
        Self {
            port: DEFAULT_PORT,
            twitch_client_id: None,
            language: None,
            check_for_updates: true,
            overlays: BTreeMap::new(),
        }
    }
}

#[derive(Debug)]
pub enum ConfigError {
    NoConfigDirectory,
    Io(PathBuf, io::Error),
    Invalid(PathBuf, serde_json::Error),
}

impl fmt::Display for ConfigError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::NoConfigDirectory => write!(formatter, "no configuration directory found"),
            Self::Io(path, error) => write!(formatter, "{}: {error}", path.display()),
            Self::Invalid(path, error) => {
                write!(formatter, "{} is not valid: {error}", path.display())
            }
        }
    }
}

impl std::error::Error for ConfigError {}

// Loading and saving
pub fn config_path(directory: &Path) -> PathBuf {
    directory.join(CONFIG_FILE)
}

pub fn load(directory: &Path) -> Result<Option<Config>, ConfigError> {
    let path = config_path(directory);
    match fs::read_to_string(&path) {
        Ok(content) => serde_json::from_str(content.trim_start_matches('\u{feff}'))
            .map(Some)
            .map_err(|error| ConfigError::Invalid(path, error)),
        Err(error) if error.kind() == io::ErrorKind::NotFound => Ok(None),
        Err(error) => Err(ConfigError::Io(path, error)),
    }
}

pub fn load_or_create(directory: &Path) -> Result<(Config, bool), ConfigError> {
    if let Some(config) = load(directory)? {
        return Ok((config, false));
    }
    let config = Config::default();
    save(directory, &config)?;
    Ok((config, true))
}

pub fn save(directory: &Path, config: &Config) -> Result<(), ConfigError> {
    let path = config_path(directory);
    let content = serde_json::to_string_pretty(config)
        .map_err(|error| ConfigError::Invalid(path.clone(), error))?;
    write_private_file(&path, &content).map_err(|error| ConfigError::Io(path, error))
}

pub fn write_private_file(path: &Path, content: &str) -> io::Result<()> {
    if let Some(directory) = path.parent() {
        create_private_directory(directory)?;
    }
    let mut temporary_name = path.as_os_str().to_owned();
    temporary_name.push(".tmp");
    let temporary_path = PathBuf::from(temporary_name);
    let mut file = private_file_options().open(&temporary_path)?;
    // A temporary file left over from an interrupted write keeps its old mode when reopened.
    #[cfg(unix)]
    restrict_permissions(&file)?;
    file.write_all(format!("{content}\n").as_bytes())?;
    drop(file);
    fs::rename(&temporary_path, path)
}

fn create_private_directory(directory: &Path) -> io::Result<()> {
    let mut builder = fs::DirBuilder::new();
    builder.recursive(true);
    #[cfg(unix)]
    {
        use std::os::unix::fs::DirBuilderExt;
        builder.mode(0o700);
    }
    builder.create(directory)
}

fn private_file_options() -> OpenOptions {
    let mut options = OpenOptions::new();
    options.write(true).create(true).truncate(true);
    #[cfg(unix)]
    {
        use std::os::unix::fs::OpenOptionsExt;
        options.mode(0o600);
    }
    options
}

#[cfg(unix)]
fn restrict_permissions(file: &fs::File) -> io::Result<()> {
    use std::os::unix::fs::PermissionsExt;
    file.set_permissions(fs::Permissions::from_mode(0o600))
}

// Tests
#[cfg(test)]
mod tests {
    use super::*;

    fn temporary_directory(name: &str) -> PathBuf {
        let directory =
            std::env::temp_dir().join(format!("streamxtras-test-{name}-{}", std::process::id()));
        let _ = fs::remove_dir_all(&directory);
        directory
    }

    #[test]
    fn creates_default_config_when_missing() {
        let directory = temporary_directory("create");
        let (config, created) = load_or_create(&directory).unwrap();
        assert_eq!(config, Config::default());
        assert!(created);
        assert!(!load_or_create(&directory).unwrap().1);
        assert!(config_path(&directory).exists());
        fs::remove_dir_all(directory).unwrap();
    }

    #[test]
    fn keeps_saved_values_and_fills_missing_ones() {
        let directory = temporary_directory("load");
        fs::create_dir_all(&directory).unwrap();
        fs::write(
            config_path(&directory),
            r#"{ "port": 50000, "unknown": true }"#,
        )
        .unwrap();
        assert_eq!(load_or_create(&directory).unwrap().0.port, 50_000);
        fs::write(config_path(&directory), "{}").unwrap();
        let (config, _) = load_or_create(&directory).unwrap();
        assert_eq!(config.port, DEFAULT_PORT);
        assert!(config.check_for_updates);
        fs::write(config_path(&directory), r#"{ "checkForUpdates": false }"#).unwrap();
        assert!(!load_or_create(&directory).unwrap().0.check_for_updates);
        fs::remove_dir_all(directory).unwrap();
    }

    #[test]
    fn accepts_a_byte_order_mark() {
        let directory = temporary_directory("bom");
        fs::create_dir_all(&directory).unwrap();
        fs::write(config_path(&directory), "\u{feff}{ \"port\": 41000 }").unwrap();
        assert_eq!(load_or_create(&directory).unwrap().0.port, 41_000);
        fs::remove_dir_all(directory).unwrap();
    }

    #[test]
    fn reports_invalid_json() {
        let directory = temporary_directory("invalid");
        fs::create_dir_all(&directory).unwrap();
        fs::write(config_path(&directory), "{ port: ").unwrap();
        assert!(matches!(
            load_or_create(&directory),
            Err(ConfigError::Invalid(..))
        ));
        fs::remove_dir_all(directory).unwrap();
    }

    #[test]
    fn saves_and_reloads() {
        let directory = temporary_directory("save");
        let mut config = Config {
            port: 40_000,
            ..Config::default()
        };
        let mut settings = serde_json::Map::new();
        settings.insert("channel".to_owned(), "test".into());
        config.overlays.insert("chatbox".to_owned(), settings);
        save(&directory, &config).unwrap();
        assert_eq!(load_or_create(&directory).unwrap().0, config);
        fs::remove_dir_all(directory).unwrap();
    }

    #[test]
    fn replaces_a_leftover_temporary_file() {
        let directory = temporary_directory("leftover");
        fs::create_dir_all(&directory).unwrap();
        let path = directory.join("private.json");
        fs::write(
            directory.join("private.json.tmp"),
            "old content that is longer",
        )
        .unwrap();
        write_private_file(&path, "{}").unwrap();
        assert_eq!(fs::read_to_string(&path).unwrap(), "{}\n");
        assert!(!directory.join("private.json.tmp").exists());
        fs::remove_dir_all(directory).unwrap();
    }

    #[cfg(unix)]
    #[test]
    fn keeps_private_files_and_new_directories_owner_only() {
        use std::os::unix::fs::PermissionsExt;
        let mode = |path: &Path| fs::metadata(path).unwrap().permissions().mode() & 0o777;
        let directory = temporary_directory("private");
        let path = directory.join("nested").join("private.json");
        write_private_file(&path, "{}").unwrap();
        assert_eq!(mode(&path), 0o600);
        assert_eq!(mode(&directory), 0o700);
        assert_eq!(mode(path.parent().unwrap()), 0o700);

        let temporary_path = path.with_extension("json.tmp");
        fs::write(&temporary_path, "").unwrap();
        fs::set_permissions(&temporary_path, fs::Permissions::from_mode(0o644)).unwrap();
        write_private_file(&path, "{}").unwrap();
        assert_eq!(mode(&path), 0o600);
        fs::remove_dir_all(directory).unwrap();
    }
}
