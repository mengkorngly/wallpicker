use std::{
    env::home_dir,
    fs,
    io::{self, ErrorKind},
    path::{Path, PathBuf},
};

use serde::{Deserialize, Serialize};

/// The last wallpapers applied, newest first
#[derive(Debug, Default, Serialize, Deserialize)]
pub struct History {
    recent: Vec<PathBuf>,
}

impl History {
    pub const MAX: usize = 10;

    /// a missing or broken file gives an empty history: losing it is not worth an error.
    pub fn load(file: &Path) -> Self {
        let raw = match fs::read_to_string(file) {
            Ok(raw) => raw,
            Err(e) if e.kind() == ErrorKind::NotFound => return Self::default(),
            Err(e) => {
                log::warn!("Could not read {}: {e}", file.display());
                return Self::default();
            }
        };

        let saved: Self = match toml::from_str(&raw) {
            Ok(saved) => saved,
            Err(e) => {
                log::warn!("Ignoring {}: {e}", file.display());
                return Self::default();
            }
        };

        // the file may have been edited, so go through `push` to apply its rules.
        let mut history = Self::default();

        for path in saved.recent.into_iter().rev() {
            history.push(path);
        }

        history
    }

    pub fn save(&self, file: &Path) -> io::Result<()> {
        let raw = toml::to_string(self).map_err(io::Error::other)?;

        if let Some(parent) = file.parent() {
            fs::create_dir_all(parent)?;
        }

        // rename is atomic, so a crash cannot leave a half-written history.
        let temp = file.with_extension("tmp");
        fs::write(&temp, raw)?;
        fs::rename(&temp, file)?;

        Ok(())
    }

    /// Put `path` first. The oldest one drops out when the history is full.
    pub fn push(&mut self, path: PathBuf) {
        self.recent.retain(|p| *p != path);
        self.recent.insert(0, path);
        self.recent.truncate(Self::MAX);
    }

    pub fn last(&self) -> Option<&Path> {
        self.recent.first().map(PathBuf::as_path)
    }

    pub fn paths(&self) -> &[PathBuf] {
        &self.recent
    }

    pub fn path() -> PathBuf {
        home_dir()
            .expect("Could not determine home directory!")
            .join("Library/Application Support/wallpicker/history.toml")
    }
}
