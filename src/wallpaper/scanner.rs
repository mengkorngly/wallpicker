use std::{
    collections::HashSet,
    fs,
    path::{Path, PathBuf},
};

use crate::{
    platform::is_package,
    wallpaper::model::{Wallpaper, WallpaperId},
};

static EXTENSIONS: &[&str] = &["jpg", "jpeg", "png", "heic", "webp"];

/// Find the images in `dirs` and their subfolders, sorted by name.
pub fn scan(dirs: &[PathBuf]) -> Vec<Wallpaper> {
    let mut wallpapers: Vec<Wallpaper> = Vec::new();
    let mut seen: HashSet<WallpaperId> = HashSet::new();

    let mut folders = dirs.to_vec();

    while let Some(dir) = folders.pop() {
        let entries = match fs::read_dir(&dir) {
            Ok(entries) => entries,
            Err(e) => {
                log::warn!("Skipping {}: {e}", dir.display());
                continue;
            }
        };

        for entry in entries.flatten() {
            if entry.file_name().to_string_lossy().starts_with('.') {
                continue;
            }

            // Links to folders are not followed, they could loop, or lead to the whole disk.
            if entry.file_type().is_ok_and(|t| t.is_dir()) {
                if !is_package(&entry.path()) {
                    folders.push(entry.path());
                }
                continue;
            }

            let Ok(canon) = fs::canonicalize(entry.path()) else {
                continue;
            };

            if !canon.is_file() || !has_image_ext(&canon) {
                continue;
            }

            let id = WallpaperId(canon.clone());

            if !seen.insert(id.clone()) {
                continue;
            }

            wallpapers.push(Wallpaper {
                id,
                name: file_name(&canon),
                path: canon,
            });
        }
    }

    wallpapers.sort_by_cached_key(|w| w.name.to_lowercase());

    wallpapers
}

fn file_name(path: &Path) -> String {
    path.file_name()
        .map(|s| s.to_string_lossy().to_string())
        .unwrap_or_default()
}

fn has_image_ext(path: &Path) -> bool {
    EXTENSIONS.contains(
        &path
            .extension()
            .and_then(|p| p.to_str())
            .unwrap_or_default()
            .to_lowercase()
            .as_str(),
    )
}
