use std::{io, path::Path, process::Command};

pub fn set_wallpaper(path: &Path) -> io::Result<()> {
    const SET_PICTURE: &str = r#"tell application "System Events" to tell every desktop to set picture to (item 1 of argv)"#;

    let output = Command::new("/usr/bin/osascript")
        .args([
            "-e",
            "on run argv",
            "-e",
            SET_PICTURE,
            "-e",
            "end run",
            "--",
        ])
        .arg(path)
        .output()?;

    if !output.status.success() {
        return Err(io::Error::other(
            String::from_utf8_lossy(&output.stderr).trim(),
        ));
    }
    Ok(())
}
