use std::path::PathBuf;

use wallpicker::{views::run, wallpaper::scanner::scan};

fn main() -> std::io::Result<()> {
    let wp_paths = [
        PathBuf::from("/Users/mengkorngly/Pictures/wallpapers"),
        PathBuf::from("/Users/mengkorngly/Pictures/wallpapers/missing"),
    ];

    let result = scan(&wp_paths);

    dbg!(&wp_paths, &result);

    run()?;

    Ok(())
}
