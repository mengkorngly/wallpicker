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

#[test]
fn nested_folders() {
    let dir = tempdir().unwrap();
    // a folder may be named like an image
    let deep = dir.path().join("sea").join("beach.jpg");

    fs::create_dir_all(&deep).unwrap();
    File::create(dir.path().join("a.png")).unwrap();
    File::create(dir.path().join("sea").join("b.jpg")).unwrap();
    File::create(deep.join("c.jpeg")).unwrap();

    let result = scan(&[dir.path().into()]);
    assert_eq!(names(&result), ["a.png", "b.jpg", "c.jpeg"]);
}

#[test]
fn subfolders_also_listed() {
    let dir = tempdir().unwrap();
    let sub = dir.path().join("sub");

    fs::create_dir_all(&sub).unwrap();
    File::create(sub.join("a.png")).unwrap();

    let result = scan(&[dir.path().into(), sub]);
    assert_eq!(names(&result), ["a.png"]);
}

#[test]
fn hidden_folder() {
    let dir = tempdir().unwrap();
    let hidden = dir.path().join(".cache");

    fs::create_dir_all(&hidden).unwrap();
    File::create(hidden.join("a.png")).unwrap();

    let result = scan(&[dir.path().into()]);
    assert_eq!(names(&result), Vec::<String>::new());
}

#[test]
fn folder_loop() {
    let dir = tempdir().unwrap();
    let sub = dir.path().join("sub");

    fs::create_dir_all(&sub).unwrap();
    File::create(sub.join("a.png")).unwrap();
    std::os::unix::fs::symlink(dir.path(), sub.join("loop")).unwrap();

    let result = scan(&[dir.path().into()]);
    assert_eq!(names(&result), ["a.png"]);
}

#[test]
fn linked_subfolder_not_allowed() {
    let dir = tempdir().unwrap();
    let other = tempdir().unwrap();

    File::create(other.path().join("a.png")).unwrap();
    std::os::unix::fs::symlink(other.path(), dir.path().join("link")).unwrap();

    let result = scan(&[dir.path().into()]);
    assert_eq!(names(&result), Vec::<String>::new());
}

#[test]
fn packages_are_skipped() {
    let dir = tempdir().unwrap();

    for pkg in ["Photos Library.photoslibrary", "Some.app"] {
        let pkg = dir.path().join(pkg);
        fs::create_dir(&pkg).unwrap();
        File::create(pkg.join("a.png")).unwrap();
    }

    let result = scan(&[dir.path().into()]);
    assert_eq!(names(&result), Vec::<String>::new());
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
