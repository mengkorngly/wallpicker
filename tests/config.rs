use std::assert_matches;

use global_hotkey::hotkey::{Code, HotKey, Modifiers};
use wallpicker::{
    config::{Config, ConfigError},
    hotkey::default_hotkey,
};

#[test]
fn parse_empty() {
    let input = "";
    let error = Config::parse(input).expect_err("Empty string must be rejected!");

    assert_matches!(error, ConfigError::Parse(..));
}

#[test]
fn parse_invalid_folders() {
    let input = "folders = {}";

    let error = Config::parse(input).expect_err("Invalid type of folders must be rejected!");

    assert_matches!(error, ConfigError::Parse(e) if e.to_string().contains("TOML parse error"));
}

#[test]
fn parse_invalid_hotkey() {
    let unrecognized_cmd = "ssh-into-you-mom";
    let input = format!(
        r#"
        folders = ["~/Pictures"]
        hotkey = "ctrl+{unrecognized_cmd}"
    "#
    );

    let error = Config::parse(&input).expect_err("Invalid hotkey must be rejected!");

    assert_matches!(error, ConfigError::Parse(e) if e.to_string().contains(&format!("Couldn't recognize \"{unrecognized_cmd}\" as a valid key for hotkey")));
}

#[test]
fn parse_empty_folders() {
    let input = "folders = []";

    let error = Config::parse(input).expect_err("Empty folders must be rejected!");

    assert_matches!(error, ConfigError::Invalid(msg) if msg == "Add at least one folder to `folders`");
}

#[test]
fn parse_relative_path() {
    let input = r#"folders = ["relative-path"]"#;

    let error = Config::parse(input).expect_err("Relative path must be rejected!");

    assert_matches!(error, ConfigError::Invalid(msg) if msg == "Folder relative-path must be absolute or start with ~/");
}

#[test]
fn parse_expand_tilde() {
    let input = r#"folders = ["~/x"]"#;

    let config = Config::parse(input).expect("~/x must be accepted!");

    assert_eq!(
        config.folders,
        vec![std::env::home_dir().unwrap().join("x")]
    );
}

#[test]
fn parse_unknown_fields() {
    let input = r#"
        folders = ["/tmp"]
        folder = ["/tmp"]
    "#;

    let error = Config::parse(input).expect_err("Unknown fields must be rejected!");

    assert_matches!(error, ConfigError::Parse(e) if e.to_string().contains("unknown field `folder`, expected `folders` or `hotkey`"));
}

#[test]
fn parse_valid_fields() {
    let input = r#"
        folders = ["~/Pictures"]
        hotkey = "ctrl+alt+cmd+e"
    "#;

    let config = Config::parse(input).expect("This config must be a valid!");

    assert_eq!(
        config.folders,
        vec![std::env::home_dir().unwrap().join("Pictures")]
    );
    assert_eq!(
        config.hotkey.id(),
        HotKey::new(
            Some(Modifiers::CONTROL | Modifiers::ALT | Modifiers::META),
            Code::KeyE
        )
        .id()
    );
}

#[test]
fn parse_missing_hotkey() {
    let input = r#"
        folders = ["~/Pictures"]
    "#;

    let config = Config::parse(input).expect("This must be a valid!");

    assert_eq!(config.hotkey.id(), default_hotkey().id());
}

#[test]
fn fallback_is_valid() {
    assert!(!Config::fallback().folders.is_empty());
}

#[test]
fn summary_is_short() {
    let input = r#"
        folders = ["/tmp"]
        folder = ["/tmp"]
    "#;

    let summary = Config::parse(input).unwrap_err().summary();

    assert_eq!(summary, "Config: unknown field `folder`, expecte…");
    assert_eq!(summary.chars().count(), ConfigError::SUMMARY_MAX);
}
