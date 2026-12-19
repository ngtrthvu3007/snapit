use std::{
    io,
    path::{Path, PathBuf},
};

use serde::{Deserialize, Serialize};

pub const DEFAULT_HOTKEY: &str = if cfg!(target_os = "macos") {
    "CommandOrControl+Shift+2"
} else {
    "PrintScreen"
};

/// `<app config dir>/config.json`. Missing fields take their defaults.
#[derive(Serialize, Deserialize, Debug, Clone, PartialEq)]
#[serde(default)]
pub struct Config {
    pub hotkey: String,
    pub autostart_initialized: bool,
}

impl Default for Config {
    fn default() -> Self {
        Self {
            hotkey: DEFAULT_HOTKEY.into(),
            autostart_initialized: false,
        }
    }
}

pub fn file_path(directory: &Path) -> PathBuf {
    directory.join("config.json")
}

/// No file → defaults (first run). Unreadable or invalid → error with the path,
/// so a typo in a hand edit isn't mistaken for a first run.
pub fn load(directory: &Path) -> Result<Config, String> {
    let path = file_path(directory);
    let with_path =
        |error: &dyn std::fmt::Display| format!("{}: {error}", path.display());
    match std::fs::read_to_string(&path) {
        Ok(text) => serde_json::from_str(&text).map_err(|error| with_path(&error)),
        Err(error) if error.kind() == io::ErrorKind::NotFound => Ok(Config::default()),
        Err(error) => Err(with_path(&error)),
    }
}

pub fn save(directory: &Path, config: &Config) -> io::Result<()> {
    std::fs::create_dir_all(directory)?;
    std::fs::write(file_path(directory), serde_json::to_string_pretty(config)?)
}

/// Config to save after a new hotkey is picked. A broken file is replaced,
/// but not with first-run state (that would re-enable autostart).
pub fn with_hotkey(loaded: Result<Config, String>, hotkey: &str) -> Config {
    let base = loaded.unwrap_or(Config {
        autostart_initialized: true,
        ..Config::default()
    });
    Config {
        hotkey: hotkey.into(),
        ..base
    }
}
