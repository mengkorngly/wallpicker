use std::collections::HashSet;
use std::os::unix::ffi::OsStrExt;
use std::path::PathBuf;
use std::process::Command;
use std::{fs, io, path::Path, time::UNIX_EPOCH};

use crate::wallpaper::model::Wallpaper;
use std::sync::atomic::{AtomicU64, Ordering};

static COUNT: AtomicU64 = AtomicU64::new(0);

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Thumb {
    Pending,
    /// A worker is making it
    InProgress,
    Ready(PathBuf),
    /// `sips` failed
    Failed,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ThumbSize {
    Slide,
}

impl ThumbSize {
    pub fn max_px(self) -> u32 {
        match self {
            Self::Slide => 1360,
        }
    }
    pub fn tag(self) -> &'static str {
        match self {
            Self::Slide => "slide",
        }
    }
}

pub fn cache_key(path: &Path) -> io::Result<String> {
    let metadata = fs::metadata(path)?;

    let nanos = metadata
        .modified()?
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_nanos();

    let result = blake3::Hasher::new()
        .update(path.as_os_str().as_bytes())
        .update(&nanos.to_le_bytes())
        .update(&metadata.len().to_le_bytes())
        .finalize()
        .to_hex();

    Ok(result.to_string())
}

pub fn thumb_name(key: &str, size: ThumbSize) -> String {
    format!("{key}-{}-{}.jpg", size.tag(), size.max_px())
}

pub fn ensure_thumbnail(
    wallpaper: &Wallpaper,
    size: ThumbSize,
    cache_dir: &Path,
) -> io::Result<PathBuf> {
    fs::create_dir_all(cache_dir)?;

    let key = cache_key(&wallpaper.path)?;

    let name = thumb_name(&key, size);
    let out = cache_dir.join(&name);

    if out.exists() {
        return Ok(out);
    }

    let pid = std::process::id();

    let temp = cache_dir.join(format!(
        "{name}.{pid}-{n}.tmp.jpg",
        n = COUNT.fetch_add(1, Ordering::Relaxed)
    ));

    let output = Command::new("/usr/bin/sips")
        .args(["-s", "format", "jpeg", "-s", "formatOptions", "80", "-Z"])
        .arg(size.max_px().to_string())
        .arg(&wallpaper.path)
        .arg("--out")
        .arg(&temp)
        .output()?;

    if !output.status.success() || !temp.exists() {
        let _ = fs::remove_file(&temp);

        return Err(io::Error::other(String::from_utf8_lossy(&output.stderr)));
    }

    fs::rename(&temp, &out)?;

    Ok(out)
}

/// Delete stale thumbnails in `cache_dir`: names not in `keep`, and temp files
/// left behind by other processes. Returns how many files were removed.
pub fn prune(cache_dir: &Path, keep: &HashSet<String>) -> io::Result<usize> {
    let pid = std::process::id();
    let mut removed = 0;

    for entry in fs::read_dir(cache_dir)? {
        let entry = match entry {
            Ok(ent) => ent,
            Err(e) => {
                log::warn!("Could not read cache entry: {e}");
                continue;
            }
        };

        match entry.file_type() {
            Ok(file_type) if file_type.is_file() => {}
            Ok(_) => continue,
            Err(e) => {
                log::warn!("Couldn't get file type for {}: {e}", entry.path().display());
                continue;
            }
        };

        let name = entry.file_name();

        if !is_stale(&name.to_string_lossy(), keep, pid) {
            continue;
        }

        match fs::remove_file(entry.path()) {
            Ok(_) => removed += 1,
            Err(e) => log::warn!("Could not remove {}: {e}", entry.path().display()),
        }
    }

    Ok(removed)
}

/// Whether a cache file name should be deleted.
/// `pid` is the current process.
fn is_stale(name: &str, keep: &HashSet<String>, pid: u32) -> bool {
    if name.ends_with(".tmp.jpg") {
        temp_pid(name) != Some(pid)
    } else if name.ends_with(".jpg") {
        !keep.contains(name)
    } else {
        false
    }
}

/// The `pid` in a temp file name, or `None` if it doesn't match.
fn temp_pid(file: &str) -> Option<u32> {
    let stem = file.strip_suffix(".tmp.jpg")?;

    let (_, tail) = stem.rsplit_once('.')?;
    tail.split_once('-')?.0.parse().ok()
}

/// the `Pending` index closest to `selected`. On the tie, it's the left one.
pub fn nearest_pending(thumbs: &[Thumb], selected: usize) -> Option<usize> {
    assert!(thumbs.is_empty() || selected < thumbs.len());

    thumbs
        .iter()
        .enumerate()
        .filter(|(_, t)| **t == Thumb::Pending)
        .min_by_key(|(idx, _)| (idx.abs_diff(selected), *idx))
        .map(|(idx, _)| idx)
}
