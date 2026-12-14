use std::path::PathBuf;
use wallpicker::wallpaper::model::{Wallpaper, WallpaperId};
use wallpicker::wallpaper::search::best_match;

#[test] // TEST: Query is empty
fn empty_query() {
    assert_eq!(best_match(&[wp("pic.png")], ""), None);
}

#[test] // TEST: Query contains whitespaces
fn white_space_query() {
    assert_eq!(best_match(&[wp("pic.png")], "  "), None);
}

#[test] // TEST: No wallpapers provided
fn empty_wps() {
    let wps: [Wallpaper; 0] = [];

    assert_eq!(best_match(&wps, "your mom!"), None);
}

#[test] // TEST: nothing matched
fn no_match() {
    assert_eq!(
        best_match(&[wp("pic-1.png"), wp("pic-2.png")], "your mom!"),
        None
    );
}

#[test] // TEST: folder name matched
fn folder_name() {
    assert_eq!(
        best_match(
            &[wp("/your-mom/you-pic.png"), wp("/your-dad/you-pic.png")],
            "your-mom"
        ),
        Some(0)
    );
}

#[test]
fn initials() {
    let wps = [wp("/w/a/aurora.jpg"), wp("/w/a/evangelion-asuka.jpg")];
    assert_eq!(best_match(&wps, "ea"), Some(1));
}

#[test] // TEST: Pick the first one escaping the letter pattern
fn ties_goes_to_first() {
    let wps = [wp("/w/a/x-1.png"), wp("/w/b/x-1.png")];
    assert_eq!(best_match(&wps, "X"), Some(0));
}

/// INFO: helper for wallpaper
fn wp(path: &str) -> Wallpaper {
    let path = PathBuf::from(path);
    let name = path.file_name().unwrap().to_string_lossy().into_owned();

    Wallpaper {
        id: WallpaperId(path.clone()),
        path,
        name,
    }
}
