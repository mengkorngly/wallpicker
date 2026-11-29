use super::model::{Wallpaper, WallpaperId};
use std::{
    ffi::OsStr,
    fs::{self, ReadDir},
    io::Result,
    path::Path,
};

pub static ALLOWED_EXTS: [&str; 5] = ["png", "jpg", "jpeg", "heic", "webp"];

pub fn scan<I, P>(dirs: I) -> Result<Vec<Wallpaper>>
where
    I: IntoIterator<Item = P>,
    P: AsRef<Path> + std::fmt::Debug,
{
    let mut wallpapers: Vec<Wallpaper> = vec![];

    for dir in dirs {
        let dir = dir.as_ref();

        let Ok(entries) = fs::read_dir(Wallpaper::expand_tilde(dir).unwrap()) else {
            continue;
        };

        read_dir_entries(entries, &mut wallpapers);
    }

    Ok(wallpapers)
}

fn read_dir_entries(read_dir: ReadDir, wallpapers: &mut Vec<Wallpaper>) {
    for entry in read_dir.flatten() {
        let path = entry.path();

        if !path.is_file() {
            continue;
        }

        let Some(ext) = path.extension().and_then(OsStr::to_str) else {
            continue;
        };

        if !ALLOWED_EXTS.contains(&ext) {
            continue;
        }

        let wallpaper = Wallpaper {
            id: WallpaperId::new(&path).unwrap(),
            name: Wallpaper::take_name(&path),
            path,
        };
        if !wallpapers.contains(&wallpaper) {
            wallpapers.push(wallpaper);
        }
    }
}
