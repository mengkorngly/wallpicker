use std::{
    collections::HashSet,
    fs,
    path::{Path, PathBuf},
};

use crate::wallpaper::model::{Wallpaper, WallpaperId};

static EXTENSIONS: &[&str] = &["jpg", "jpeg", "png", "heic", "webp"];

pub fn scan(dirs: &[PathBuf]) -> Vec<Wallpaper> {
    let mut wallpapers: Vec<Wallpaper> = Vec::new();
    let mut seen: HashSet<WallpaperId> = HashSet::new();

    for dir in dirs {
        let entries = match fs::read_dir(dir) {
            Ok(entries) => entries,
            Err(e) => {
                eprintln!("Skipping {}: {e}", dir.display());
                continue;
            }
        };

        for entry in entries.flatten() {
            if entry.file_name().to_string_lossy().starts_with('.') {
                continue;
            }
            let Ok(canon) = fs::canonicalize(entry.path()) else {
                continue;
            };

            if !canon.is_file() || !has_image_ext(&canon) {
                dbg!(&entry.path());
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
