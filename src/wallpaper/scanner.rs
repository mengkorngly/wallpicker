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

#[cfg(test)]
mod tests {
    use crate::wallpaper::scanner::scan;
    use std::{env, fs, path::PathBuf};

    #[test]
    fn scan_on_non_exisiting_dirs() {
        let tmpdir = env::temp_dir().display().to_string();

        let notfound_wp_dirs = vec![
            PathBuf::from(format!("{tmpdir}/wallpapers/notfound_wallpaper")),
            PathBuf::from(format!("{tmpdir}/wallpapers/notfound_wallpaper2")),
        ];
        create_tmp_test_dir(None);
        let _ = fs::remove_dir(format!(
            "{}/wallpapers/",
            env::temp_dir().display().to_string()
        ));

        let result = scan(&notfound_wp_dirs);

        assert!(result.is_ok()); // TEST: ensure that it won't produce any errors.
        assert_eq!(result.unwrap(), []); // TEST: fallback as an empty vec.
        remove_tmp_test_dir();
    }

    #[test]
    fn scan_empty_dir() {
        let tmp_dir = env::temp_dir().display().to_string();
        let tmp_paths = vec![
            PathBuf::from(format!("{tmp_dir}/wallpapers/empty")),
            PathBuf::from(format!("{tmp_dir}/wallpapers/empty2")),
        ];
        create_tmp_test_dir(Some(&tmp_paths));

        let result = scan(&tmp_paths);

        assert!(result.is_ok());
        assert_eq!(result.unwrap(), []);

        remove_tmp_test_dir();
    }

    /// TODO: create tmp dirs
    #[test]
    fn scan_nested_dir() {
        let tmpdir = env::temp_dir().display().to_string();
        let tmp_paths = vec![
            PathBuf::from(format!("{tmpdir}/wallpapers/sub_dir")),
            PathBuf::from(format!("{tmpdir}/wallpapers/sub_dir/nested")),
        ];

        create_tmp_test_dir(Some(&tmp_paths));

        let read_dir = fs::read_dir(tmp_paths[0].display().to_string());
        assert!(read_dir.is_ok());
        let read_dir = fs::read_dir(tmp_paths[1].display().to_string());
        assert!(read_dir.is_ok()); // TEST: ensure that the nested dir existed.

        let result = scan(tmp_paths);

        assert!(result.is_ok());
        assert_eq!(result.unwrap().len(), 0); // TEST: No files wrote to these dirs, so it should be empty

        remove_tmp_test_dir();
    }

    /// TODO: create tmp dirs
    /// TODO: create some random files with extensions
    /// TODO: expected file extensions: "png", "jpg", "jpeg", "heic", "webp"
    #[test]
    fn scan_nested_dir_containing_files() {
        let tmpdir = env::temp_dir().display().to_string();
        let tmp_paths = vec![
            PathBuf::from(format!("{tmpdir}/wallpapers/sub_dir")),
            PathBuf::from(format!("{tmpdir}/wallpapers/sub_dir/nested")),
        ];
        create_tmp_test_dir(Some(&tmp_paths));

        let files = [
            "unicorn.png",
            "unicorn.jpg",
            "unicorn.jpeg",
            "unicorn.heic",
            "unicorn.webp",
            // NOTE: this is unwanted file extension
            "unicorn.txt",
        ];

        for file in files {
            let _ = fs::File::create(format!("{}/{file}", &tmp_paths[1].display().to_string()));
        }

        let result = scan(&tmp_paths);

        assert!(result.is_ok());
        assert_eq!(
            result.unwrap().len(),
            files.len() - 1 /* exclude that `txt` file */
        );

        remove_tmp_test_dir();
    }

    fn create_tmp_test_dir(paths: Option<&Vec<PathBuf>>) {
        remove_tmp_test_dir();
        println!("temporary dir: {}\n", env::temp_dir().display());
        if let Some(paths) = paths {
            // NOTE: if explicit paths
            for path in paths {
                let _ = fs::create_dir_all(path.display().to_string());
            }
        } else {
            // NOTE: if not explicit paths, fallback to `wallpapers`
            let _ = fs::create_dir(format!(
                "{}/wallpapers",
                env::temp_dir().display().to_string()
            ));
        }
    }

    fn remove_tmp_test_dir() {
        let _ = fs::remove_dir_all(format!(
            "{}/wallpapers",
            env::temp_dir().display().to_string()
        ));
    }
}
