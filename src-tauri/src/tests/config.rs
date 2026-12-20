use std::path::PathBuf;

use crate::config::{Config, DEFAULT_HOTKEY, file_path, load, save, with_hotkey};

/// A fresh, empty temp directory per test.
fn temporary_directory(name: &str) -> PathBuf {
    let directory =
        std::env::temp_dir().join(format!("snapit-test-{name}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&directory);
    directory
}

fn write_config(directory: &PathBuf, text: &str) {
    std::fs::create_dir_all(directory).unwrap();
    std::fs::write(file_path(directory), text).unwrap();
}

fn config(hotkey: &str, autostart_initialized: bool) -> Config {
    Config {
        hotkey: hotkey.into(),
        autostart_initialized,
        save_folder: None,
    }
}

#[test]
fn missing_config_gives_default() {
    let loaded = load(&temporary_directory("missing")).unwrap();
    assert_eq!(loaded.hotkey, DEFAULT_HOTKEY);
    assert!(!loaded.autostart_initialized);
}

#[test]
fn invalid_config_is_an_error() {
    let directory = temporary_directory("invalid");
    write_config(&directory, "{oops");
    // a typo must not count as a first run (that would overwrite the file and re-enable autostart)
    assert!(load(&directory).is_err());
}

#[test]
fn partial_config_fills_defaults() {
    let directory = temporary_directory("partial");
    write_config(&directory, r#"{"hotkey":"F1"}"#);
    assert_eq!(load(&directory).unwrap(), config("F1", false));
}

#[test]
fn roundtrip_creates_directory() {
    let directory = temporary_directory("roundtrip");
    save(&directory, &config("F1", true)).unwrap();
    assert_eq!(load(&directory).unwrap(), config("F1", true));
}

#[test]
fn with_hotkey_keeps_other_settings() {
    assert_eq!(
        with_hotkey(Ok(config("F1", false)), "F2"),
        config("F2", false)
    );
}

#[test]
fn with_hotkey_on_broken_file_does_not_retrigger_first_launch() {
    // a broken file is replaced, but not with first-run state (that would re-enable autostart)
    assert_eq!(with_hotkey(Err("bad".into()), "F2"), config("F2", true));
}

#[test]
fn save_folder_roundtrips_and_is_optional() {
    let directory = temporary_directory("folder");
    let with_folder = Config {
        save_folder: Some("/tmp/shots".into()),
        ..config("F1", true)
    };
    save(&directory, &with_folder).unwrap();
    assert_eq!(load(&directory).unwrap(), with_folder);
    // an old config without the field still loads
    write_config(
        &directory,
        r#"{"hotkey":"F1","autostart_initialized":true}"#,
    );
    assert_eq!(load(&directory).unwrap().save_folder, None);
}
