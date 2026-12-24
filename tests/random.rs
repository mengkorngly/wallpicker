use std::{collections::HashSet, path::Path};

use wallpicker::wallpaper::{
    model::{Wallpaper, WallpaperId},
    random::pick,
};

fn wallpapers(names: &[&str]) -> Vec<Wallpaper> {
    names
        .iter()
        .map(|name| Wallpaper {
            id: WallpaperId(name.into()),
            path: name.into(),
            name: name.to_string(),
        })
        .collect()
}

#[test]
fn nothing_to_pick() {
    let mut rng = fastrand::Rng::with_seed(1);

    assert!(pick(&[], None, &mut rng).is_none());
    assert!(pick(&[], Some(Path::new("a.jpg")), &mut rng).is_none());
}

#[test]
fn only_one_can_repeat() {
    let mut rng = fastrand::Rng::with_seed(1);
    let all = wallpapers(&["a.jpg"]);

    let picked = pick(&all, Some(Path::new("a.jpg")), &mut rng).unwrap();

    assert_eq!(picked.name, "a.jpg");
}

#[test]
fn never_repeats_the_last_one() {
    let mut rng = fastrand::Rng::with_seed(1);
    let all = wallpapers(&["a.jpg", "b.jpg", "c.jpg"]);

    let picked: HashSet<&str> = (0..100)
        .map(|_| pick(&all, Some(Path::new("b.jpg")), &mut rng).unwrap())
        .map(|wp| wp.name.as_str())
        .collect();

    assert_eq!(picked, HashSet::from(["a.jpg", "c.jpg"]));
}

#[test]
fn every_wallpaper_can_be_picked() {
    let mut rng = fastrand::Rng::with_seed(1);
    let all = wallpapers(&["a.jpg", "b.jpg", "c.jpg"]);

    let picked: HashSet<&str> = (0..100)
        .map(|_| pick(&all, None, &mut rng).unwrap().name.as_str())
        .collect();

    assert_eq!(picked.len(), all.len());
}
