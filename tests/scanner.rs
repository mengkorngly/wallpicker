use std::fs::{self, File};

use tempfile::tempdir;
use wallpicker::wallpaper::{model::Wallpaper, scanner::scan};

#[test]
fn same_folder_twice() {
    let dir = tempdir().unwrap();
    File::create(dir.path().join("a.jpg")).unwrap();
    let result = scan(&[dir.path().into(), dir.path().into()]);
    assert_eq!(names(&result), ["a.jpg"]);
}

#[test]
fn different_spelling_same_folder() {
    let dir = tempdir().unwrap();
    File::create(dir.path().join("a.jpg")).unwrap();
    let result = scan(&[dir.path().into(), dir.path().join(".")]);
    assert_eq!(names(&result), ["a.jpg"]);
}

#[test]
fn symlinked_file() {
    let dir = tempdir().unwrap();
    File::create(dir.path().join("a.jpg")).unwrap();
    std::os::unix::fs::symlink(dir.path().join("a.jpg"), dir.path().join("link.jpg")).unwrap();
    let result = scan(&[dir.path().into()]);
    assert_eq!(names(&result), ["a.jpg"]); // name comes from the target
}

#[test]
fn symlinked_folder() {
    let dir = tempdir().unwrap();
    let other = tempdir().unwrap();
    File::create(dir.path().join("a.jpg")).unwrap();
    let alias = other.path().join("alias");
    std::os::unix::fs::symlink(dir.path(), &alias).unwrap();
    let result = scan(&[dir.path().into(), alias]);
    assert_eq!(names(&result), ["a.jpg"]);
}

/// TODO: create files: [a.jpg, B.PNG, c.HEIC, notes.txt, noext]
///
/// TEST: expected result: ["a.jpg", "B.PNG", "c.HEIC"]
#[test]
fn extension_filter() {
    let dir = tempdir().unwrap();
    let files = ["a.jpg", "B.PNG", "c.HEIC", "notes.txt", "noext"];

    // NOTE: create files in the tempdir
    for file in files {
        File::create(dir.path().join(file)).unwrap();
    }

    let result = scan(&[dir.path().into()]);
    // NOTE: only the files with the expected extensions should be returned
    assert_eq!(names(&result), ["a.jpg", "B.PNG", "c.HEIC"]);
}

#[test]
fn dotfiles() {
    let dir = tempdir().unwrap();
    // ._a.jpg, a.jpg
    File::create(dir.path().join(".hidden.png")).unwrap();
    File::create(dir.path().join("._a.png")).unwrap();
    File::create(dir.path().join("a.png")).unwrap();
    let result = scan(&[dir.path().into()]);

    assert_eq!(names(&result), &["a.png"]);
}

#[test]
fn missing_folder() {
    let dir = tempdir().unwrap();

    // NOTE: create a file in the existing folder
    File::create(dir.path().join("a.png")).unwrap();

    let result = scan(&[dir.path().join("missing"), dir.path().into()]);
    assert_eq!(names(&result), &["a.png"]);
}

#[test]
fn top_level_only() {
    let dir = tempdir().unwrap();
    let subdir = dir.path().join("subdir");
    let other_subdir = dir.path().join("trip.jpg");

    // NOTE: create sub-dirs inside the main dir
    fs::create_dir(&subdir).unwrap();
    fs::create_dir(other_subdir).unwrap();

    // NOTE: create a file in the subdir and expect it to be ignored
    File::create(subdir.join("should-ignore.png")).unwrap();

    let result = scan(&[dir.path().into()]); // NOTE: scan the main dir only
    assert_eq!(names(&result), Vec::<String>::new()); // NOTE: no files should be found
}

#[test]
fn sort_results() {
    let dir = tempdir().unwrap();
    let inputs = ["b.jpg", "A.jpg", "C.jpg"];
    let expected = ["A.jpg", "b.jpg", "C.jpg"];

    for file in inputs {
        File::create(dir.path().join(file)).unwrap();
    }

    let result = scan(&[dir.path().into()]);
    assert_eq!(names(&result), expected);
}

/// TODO:
/// - create a.jpg, symlink link.jpg to it
/// - delete a.jpg, scan, and expect []
#[test]
fn broken_symlink() {
    let dir = tempdir().unwrap();

    File::create(dir.path().join("a.jpg")).unwrap();

    std::os::unix::fs::symlink(dir.path().join("a.jpg"), dir.path().join("link.jpg")).unwrap();

    // NOTE: delete the original file, leaving the symlink broken
    fs::remove_file(dir.path().join("a.jpg")).unwrap();

    let result = scan(&[dir.path().into()]);
    assert_eq!(names(&result), Vec::<String>::new());
}

/// NOTE: Helper
fn names(wallpapers: &[Wallpaper]) -> Vec<String> {
    wallpapers.iter().map(|w| w.name.clone()).collect()
}
