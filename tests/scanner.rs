use std::{fs, path::PathBuf};

use wallpicker::wallpaper::scanner::scan;

static WP_DIR_NAME: &str = "wallpapers";

#[test]
fn scan_non_exisiting_dirs() {
    force_remove_tmp_wp();

    let wp_dir = tmp_wp_dir();
    let wp_paths = [
        PathBuf::from(format!("{wp_dir}/404")),
        PathBuf::from(format!("{wp_dir}/404_2")),
    ]; // NOTE: these directories haven't created yet!

    let result = scan(wp_paths);

    assert!(result.is_ok()); // TEST: make sure it won't produce any errors
    assert_eq!(result.unwrap(), []); // TEST: fallback to empty vec.
}

#[test]
fn scan_non_exisiting_files() {
    force_remove_tmp_wp();

    let wp_dir = tmp_wp_dir();
    let wp_paths = vec![
        PathBuf::from(format!("{wp_dir}")),
        PathBuf::from(format!("{wp_dir}/sub_dir")),
    ];

    for path in &wp_paths {
        let _ = fs::create_dir_all(path);
    }

    let result = scan(&wp_paths);

    assert!(result.is_ok()); // TEST: directories existed, but no files still ok.
    assert_eq!(result.unwrap(), []); // TEST: fallback to empty vec.

    force_remove_tmp_wp();
}

#[test]
fn scan_files_one_level_dir() {
    force_remove_tmp_wp();

    let wp_dir = tmp_wp_dir();
    let wp_paths = vec![
        PathBuf::from(format!("{wp_dir}/wp")),
        PathBuf::from(format!("{wp_dir}/wp_2")),
    ];

    for path in &wp_paths {
        let _ = fs::create_dir_all(path);
    }

    let mock_files = [
        "unicorn.png",
        "unicorn.jpg",
        "unicorn.jpeg",
        "unicorn.heic",
        "unicorn.webp",
        // WARN: these files shouldn't included!
        "unicorn.txt",
        "unicorn.pdf",
    ];

    // NOTE: to prove, we put these files into directories.
    //
    // WARN: those directories contain the same files, so we expected the result that won't count
    // duplicated files.
    for path in &wp_paths {
        for file in mock_files {
            let file_path = format!("{}/{}", path.display().to_string(), file);
            let _ = fs::File::create(file_path);
        }
    }

    let result = scan(&wp_paths);

    assert!(result.is_ok());
    // NOTE: `- 2` means we expected to not included those non-wallpaper types.
    assert_eq!(result.unwrap().len(), mock_files.len() - 2);

    force_remove_tmp_wp();
}

// WARN:  Helpers
fn tmp_dir() -> String {
    // NOTE: temp_dir() return a string containing suffix `/`
    std::env::temp_dir().display().to_string()
}
fn tmp_wp_dir() -> String {
    format!("{}{WP_DIR_NAME}", tmp_dir())
}

fn force_remove_tmp_wp() {
    let wp_dir = tmp_wp_dir();
    let _ = fs::remove_dir_all(wp_dir);
}
