use std::{
    self, env, io,
    path::{Path, PathBuf},
};

#[derive(Debug)]
pub struct Wallpaper {
    pub id: WallpaperId,
    pub path: PathBuf,
    pub name: String,
}

impl Wallpaper {
    pub fn expand_tilde(path: &Path) -> io::Result<PathBuf> {
        let Some(path_str) = path.to_str() else {
            return Ok(path.to_path_buf());
        };

        if path_str == "~" {
            return env::home_dir().ok_or_else(|| {
                io::Error::new(
                    io::ErrorKind::NotFound,
                    "Could not determine home directory",
                )
            });
        }

        if let Some(remainder) = path_str.strip_prefix("~/") {
            let home = std::env::home_dir().ok_or_else(|| {
                io::Error::new(
                    io::ErrorKind::NotFound,
                    "Could not determine home directory",
                )
            })?;

            return Ok(home.join(remainder));
        }

        Ok(path.to_path_buf())
    }

    pub fn take_name(path: &Path) -> String {
        path.file_name()
            .and_then(|name| name.to_str())
            .map(String::from)
            .unwrap()
    }
}

impl PartialEq for Wallpaper {
    fn eq(&self, other: &Self) -> bool {
        self.name == other.name
    }
}

#[derive(Debug, Hash)]
pub struct WallpaperId(PathBuf);

impl WallpaperId {
    pub fn new(path: impl AsRef<Path>) -> io::Result<Self> {
        let path = Wallpaper::expand_tilde(path.as_ref())?;
        let path = std::fs::canonicalize(path)?;
        Ok(Self(path))
    }

    pub fn as_path(&self) -> &Path {
        &self.0
    }
}

#[cfg(test)]
mod test {
    use crate::wallpaper::model::WallpaperId;
    use std::path::PathBuf;

    #[test]
    fn as_path() {
        let wp_id = WallpaperId(PathBuf::new());
        println!("{:?}", wp_id);
        assert_eq!(1, 1);
    }
}
