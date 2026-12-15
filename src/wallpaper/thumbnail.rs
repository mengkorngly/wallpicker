use std::os::unix::ffi::OsStrExt;
use std::path::PathBuf;
use std::process::Command;
use std::{fs, io, path::Path, time::UNIX_EPOCH};

use crate::wallpaper::model::Wallpaper;
use std::sync::atomic::{AtomicU64, Ordering};

static COUNT: AtomicU64 = AtomicU64::new(0);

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

fn cache_key(path: &Path) -> io::Result<String> {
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

fn thumb_name(key: &str, size: ThumbSize) -> String {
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
