use std::{
    fs,
    path::{Path, PathBuf},
};

use tempfile::tempdir;
use wallpicker::wallpaper::history::History;

#[test]
fn newest_first_without_duplicates() {
    let history = history(&["a.jpg", "b.jpg", "a.jpg"]);

    assert_eq!(history.paths(), [Path::new("a.jpg"), Path::new("b.jpg")]);
    assert_eq!(history.last(), Some(Path::new("a.jpg")));
}

#[test]
fn oldest_drops_out() {
    let mut history = History::default();

    for i in 0..=History::MAX {
        history.push(PathBuf::from(format!("{i}.jpg")));
    }

    assert_eq!(history.paths().len(), 10);
    // maximum allowed is 10, but we push 11 item (0..=10). so the first one must be drops out.
    assert!(!history.paths().contains(&"0.jpg".into()));
}

#[test]
fn survives_a_restart() {
    let dir = tempdir().unwrap();

    // folder does not exist yet, like on the first launch
    let file = dir.path().join("wallpicker/history.toml");
    let saved = history(&[r#"/a "quoted" & é.jpg"#, "/b.jpg"]);

    saved.save(&file).unwrap();

    assert_eq!(History::load(&file).paths(), saved.paths());
}

#[test]
fn missing_file_is_empty() {
    let dir = tempdir().unwrap();

    let history = History::load(&dir.path().join("history.toml"));

    assert!(history.paths().is_empty());
}

#[test]
fn broken_file_empty() {
    let dir = tempdir().unwrap();
    let file = dir.path().join("history.toml");

    fs::write(&file, "recent = [").unwrap();

    assert!(History::load(&file).paths().is_empty());
}

/// NOTE: a small helper for creating default history.
fn history(paths: &[&str]) -> History {
    let mut history = History::default();
    for path in paths {
        history.push(path.into());
    }

    history
}
