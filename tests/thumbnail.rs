use std::{fs, path::Path};

use tempfile::tempdir;
use wallpicker::wallpaper::{
    model::Wallpaper,
    scanner::scan,
    thumbnail::{ThumbSize, ensure_thumbnail},
};

// NOTE: Helper function to create a wallpaper with a given width and height in the specific dir.
fn wallpaper_with(dir: &Path, w: u32, h: u32) -> Wallpaper {
    image::RgbImage::from_pixel(w, h, image::Rgb([200, 60, 60]))
        .save(dir.join("a.png"))
        .unwrap();
    scan(&[dir.into()]).remove(0)
}

#[test]
fn slide_size() {
    let src = tempdir().unwrap();
    let cache = tempdir().unwrap();
    let wp = wallpaper_with(src.path(), 2720, 1700);
    let out = ensure_thumbnail(&wp, ThumbSize::Slide, cache.path()).unwrap();

    let (w, h) = image::image_dimensions(&out).unwrap();

    assert_eq!((w, h), (1360, 850));
}

#[test]
fn size_in_name() {
    let src = tempdir().unwrap();
    let cache = tempdir().unwrap();
    let wp = wallpaper_with(src.path(), 2720, 1700);

    let out = ensure_thumbnail(&wp, ThumbSize::Slide, cache.path()).unwrap();
    let name = out.file_name().unwrap().to_str().unwrap();

    assert!(name.ends_with("-slide-1360.jpg"), "{name}")
}

#[test]
fn cache_hit() {
    let src = tempdir().unwrap();
    let cache = tempdir().unwrap();
    let wp = wallpaper_with(src.path(), 3000, 2000);

    let first = ensure_thumbnail(&wp, ThumbSize::Slide, cache.path()).unwrap();
    let before = fs::metadata(&first).unwrap().modified().unwrap();

    let second = ensure_thumbnail(&wp, ThumbSize::Slide, cache.path()).unwrap();
    let after = fs::metadata(&second).unwrap().modified().unwrap();

    assert_eq!(first, second);
    assert_eq!(before, after);
}

#[test]
fn source_changed() {
    let src = tempdir().unwrap();
    let cache = tempdir().unwrap();

    let wp = wallpaper_with(src.path(), 3000, 2000);
    let first = ensure_thumbnail(&wp, ThumbSize::Slide, cache.path()).unwrap();

    let wp2 = wallpaper_with(src.path(), 2000, 1000);
    let second = ensure_thumbnail(&wp2, ThumbSize::Slide, cache.path()).unwrap();

    assert_ne!(first, second);
    assert!(first.exists() && second.exists());
}

#[test]
fn bad_input() {
    let src = tempdir().unwrap();
    let cache = tempdir().unwrap();
    let bad_input = b"not an image";

    fs::write(src.path().join("bad.jpg"), bad_input).unwrap();

    let wp = scan(&[src.path().into()]).remove(0);

    assert!(ensure_thumbnail(&wp, ThumbSize::Slide, cache.path()).is_err());
    assert_eq!(fs::read_dir(cache.path()).unwrap().count(), 0);
}
