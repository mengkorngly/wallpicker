use std::env::home_dir;

use wallpicker::{app, instance::Instance, logging};

fn main() -> std::io::Result<()> {
    let lock_path = home_dir()
        .expect("Could not determine home directory!")
        .join("Library/Caches/wallpicker/wallpicker.lock");

    let _instance = match Instance::claim(&lock_path) {
        Ok(Instance::AlreadyRunning) => {
            eprintln!("wallpicker is already running");
            return Ok(());
        }
        Ok(first) => Some(first),
        // Lock problem must never stop the app from running.
        Err(e) => {
            eprintln!("single-instance check skipped: {e}");
            None
        }
    };

    if let Err(e) = logging::init() {
        eprintln!("logging disabled: {e}");
    }

    app::run()?;

    Ok(())
}
