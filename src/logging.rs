use std::{env::home_dir, fs, io, path::PathBuf, process::Command};

use log::LevelFilter;
use simplelog::{
    ColorChoice, CombinedLogger, ConfigBuilder, TermLogger, TerminalMode, WriteLogger,
};

pub fn init() -> io::Result<()> {
    let log_dir = log_dir();

    fs::create_dir_all(&log_dir)?;

    let log_path = log_dir.join("wallpicker.log");

    match fs::rename(&log_path, log_dir.join("wallpicker.old.log")) {
        Ok(()) => {}
        // first launch: nothing to keep
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => {}
        Err(e) => return Err(e),
    }

    let file = fs::File::create(&log_path)?;

    let mut builder = ConfigBuilder::new();

    let _ = builder.set_time_offset_to_local();
    builder.set_target_level(LevelFilter::Error);
    builder.set_location_level(LevelFilter::Error);

    let config = builder.build();

    let level = if cfg!(debug_assertions) { LevelFilter::Debug } else { LevelFilter::Info };

    CombinedLogger::init(vec![
        TermLogger::new(
            level,
            config.clone(),
            TerminalMode::Stderr,
            ColorChoice::Auto,
        ),
        WriteLogger::new(level, config, file),
    ])
    .map_err(io::Error::other)?;

    let default_hook = std::panic::take_hook();
    std::panic::set_hook(Box::new(move |info| {
        log::error!("{info}");
        default_hook(info);
    }));

    Ok(())
}

/// Show the log folder in Finder
pub fn open() {
    if let Err(e) = Command::new("open").arg(log_dir()).spawn() {
        log::error!("Could not open the logs: {e}");
    }
}

/// Folder with the current and the previous log
fn log_dir() -> PathBuf {
    home_dir()
        .expect("Could not determine home directory!")
        .join("Library/Logs/wallpicker")
}
