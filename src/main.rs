use std::path::PathBuf;
use wallpicker::{views::run, wallpaper::scanner::scan};

fn main() -> std::io::Result<()> {
    let wallpapers = scan(vec![
        PathBuf::from("~/Pictures/wallpapers"),
        PathBuf::from("~/Pictures/wp"),
    ])?;
    println!("{wallpapers:#?}");
    println!("length: {}", wallpapers.len());

    run()?;

    Ok(())
}
