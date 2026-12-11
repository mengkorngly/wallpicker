use wallpicker::{app, logging};

fn main() -> std::io::Result<()> {
    if let Err(e) = logging::init() {
        eprintln!("logging disabled: {e}");
    }

    app::run()?;

    Ok(())
}
