use std::path::Path;

use crate::wallpaper::model::Wallpaper;

/// Pick a random wallpaper other than `last`, unless `last` is the only one.
pub fn pick<'a>(
    wallpapers: &'a [Wallpaper],
    last: Option<&Path>,
    rng: &mut fastrand::Rng,
) -> Option<&'a Wallpaper> {
    let others: Vec<&Wallpaper> = wallpapers
        .iter()
        .filter(|wp| Some(wp.path.as_path()) != last)
        .collect();

    rng.choice(others).or(wallpapers.first())
}
