use std::{env::home_dir, fs, io::ErrorKind, path::PathBuf};

use crate::hotkey::default_hotkey;
use global_hotkey::hotkey::HotKey;
use serde::Deserialize;

const DEFAULT_CONFIG_TEMPLATE: &str = include_str!("../assets/default.config.toml");

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Config {
    /// Wallpaper's folders
    pub folders: Vec<PathBuf>,
    #[serde(default = "default_hotkey")]
    pub hotkey: HotKey,
}

impl Config {
    pub fn load() -> Result<Self, ConfigError> {
        let cf_path = Self::path();

        let map_io_err_op = |source| ConfigError::Io {
            path: cf_path.clone(),
            source,
        };

        let raw = match fs::read_to_string(&cf_path) {
            Ok(r) => r,
            Err(e) if e.kind() == ErrorKind::NotFound => {
                if let Some(parent) = cf_path.parent() {
                    fs::create_dir_all(parent).map_err(|source| ConfigError::Io {
                        path: parent.to_path_buf(),
                        source,
                    })?;
                }

                fs::write(&cf_path, DEFAULT_CONFIG_TEMPLATE).map_err(map_io_err_op)?;

                DEFAULT_CONFIG_TEMPLATE.to_string()
            }
            Err(e) => return Err(map_io_err_op(e)),
        };

        let config = Self::parse(&raw)?;

        Ok(config)
    }

    /// The shipped default config, used when the user's file can't be loaded at launch
    pub fn fallback() -> Self {
        Self::parse(DEFAULT_CONFIG_TEMPLATE).expect("the default config is valid")
    }

    pub fn parse(raw: &str) -> Result<Self, ConfigError> {
        let mut config: Self = toml::from_str(raw)?;

        if config.folders.is_empty() {
            return Err(ConfigError::Invalid(
                "Add at least one folder to `folders`".into(),
            ));
        }

        let home = home_dir().expect("Could not determine home directory!");

        for folder in &mut config.folders {
            if let Ok(rest) = folder.strip_prefix("~") {
                *folder = home.join(rest);
            }

            if folder.is_relative() {
                return Err(ConfigError::Invalid(format!(
                    "Folder {} must be absolute or start with ~/",
                    folder.display()
                )));
            }
        }

        Ok(config)
    }

    pub fn open() {
        if let Err(e) = std::process::Command::new("open")
            .arg("-t")
            .arg(Config::path())
            .spawn()
        {
            log::error!("Could not open config: {e}");
        }
    }

    pub fn path() -> PathBuf {
        home_dir()
            .expect("Could not determine home directory!")
            .join(".config/wallpicker/config.toml")
    }
}

#[derive(Debug)]
pub enum ConfigError {
    /// Parsing config error
    Parse(toml::de::Error),
    /// Invalid config
    Invalid(String),
    /// IO error
    Io {
        /// Path involved.
        path: PathBuf,
        /// Underlying I/O failure.
        source: std::io::Error,
    },
}

impl std::fmt::Display for ConfigError {
    fn fmt(&self, fmt: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Parse(e) => write!(fmt, "Invalid config.toml: {e}"),
            Self::Invalid(msg) => write!(fmt, "Invalid config.toml: {msg}"),
            Self::Io { path, source } => {
                write!(fmt, "Could not access {}: {source}", path.display())
            }
        }
    }
}

impl ConfigError {
    /// Max config error on the tray menu.
    pub const SUMMARY_MAX: usize = 40;

    /// One short line for a menu item
    pub fn summary(&self) -> String {
        let detail = match self {
            Self::Parse(e) => e.message().lines().next().unwrap_or_default().to_string(),
            Self::Invalid(msg) => msg.clone(),
            Self::Io { .. } => return "Could not read config.toml".into(),
        };

        let text = format!("Config: {detail}");

        if text.chars().count() <= Self::SUMMARY_MAX {
            return text;
        }

        text.chars()
            .take(Self::SUMMARY_MAX - 1)
            .chain(['…'])
            .collect()
    }
}

impl From<toml::de::Error> for ConfigError {
    fn from(value: toml::de::Error) -> Self {
        ConfigError::Parse(value)
    }
}
