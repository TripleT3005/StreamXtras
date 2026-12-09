use std::error::Error;
use std::fmt;
use std::io;
use std::path::Path;

use crate::config::{self, ConfigError};
use crate::dialog;
use crate::i18n::{self, Translations};

// Types
#[derive(Debug)]
pub struct PortUnavailable {
    pub port: u16,
    pub error: io::Error,
}

impl fmt::Display for PortUnavailable {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            formatter,
            "port {} is not available: {}",
            self.port, self.error
        )
    }
}

impl Error for PortUnavailable {}

// Reporting
// Release builds have no console and the app is usually started without a terminal, so the
// reason is shown in a dialog as well.
pub fn report(error: &(dyn Error + 'static), web_root: &Path) {
    eprintln!("streamxtras: {error}");
    let config_dir = crate::paths::config_dir();
    let language = config_dir
        .as_deref()
        .and_then(|directory| config::load(directory).ok().flatten())
        .and_then(|config| config.language);
    let directories = config_dir
        .as_deref()
        .map_or_else(Vec::new, |directory| i18n::directories(web_root, directory));
    let translations = Translations::load(language.as_deref(), &directories);
    dialog::show_error(
        &translations.text(i18n::START_FAILED),
        &detail(error, &translations),
        translations.is_right_to_left(),
    );
}

fn detail(error: &(dyn Error + 'static), translations: &Translations) -> String {
    if let Some(ConfigError::Invalid(path, parse_error)) = error.downcast_ref::<ConfigError>() {
        return translations.format(
            i18n::START_CONFIG_INVALID,
            &[
                ("file", &path.display().to_string()),
                ("error", &parse_error.to_string()),
            ],
        );
    }
    if let Some(port_error) = error.downcast_ref::<PortUnavailable>() {
        return translations.format(
            i18n::START_PORT_UNAVAILABLE,
            &[
                ("port", &port_error.port.to_string()),
                ("error", &port_error.error.to_string()),
            ],
        );
    }
    error.to_string()
}

// Tests
#[cfg(test)]
mod tests {
    use std::path::PathBuf;

    use super::*;

    fn translations(code: &str) -> Translations {
        let languages = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
            .join("..")
            .join("web")
            .join("lang");
        Translations::load(Some(code), &[languages])
    }

    fn invalid_config() -> ConfigError {
        let parse_error = serde_json::from_str::<serde_json::Value>(
            "{\n  \"port\": 1\n  \"language\": \"de\"\n}",
        )
        .unwrap_err();
        ConfigError::Invalid(PathBuf::from("config.json"), parse_error)
    }

    #[test]
    fn explains_an_invalid_settings_file_with_line_and_column() {
        let text = detail(&invalid_config(), &translations("en"));
        assert!(text.contains("config.json"), "{text}");
        assert!(text.contains("line 3 column 3"), "{text}");
        assert!(!text.contains('{'), "{text}");
    }

    #[test]
    fn explains_an_unavailable_port_in_the_chosen_language() {
        let error = PortUnavailable {
            port: 47_821,
            error: io::Error::from(io::ErrorKind::AddrInUse),
        };
        let english = detail(&error, &translations("en"));
        let german = detail(&error, &translations("de"));
        assert!(english.contains("47821"), "{english}");
        assert!(german.contains("47821"), "{german}");
        assert_ne!(english, german);
        assert_eq!(
            error.to_string(),
            format!("port 47821 is not available: {}", error.error)
        );
    }

    #[test]
    fn shows_other_errors_as_they_are() {
        let error: Box<dyn Error> = "tray icon could not be created".into();
        assert_eq!(
            detail(&*error, &translations("de")),
            "tray icon could not be created"
        );
    }
}
