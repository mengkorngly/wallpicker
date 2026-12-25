use std::{collections::HashSet, fs, path::Path};

use tempfile::tempdir;
use wallpicker::wallpaper::{
    model::Wallpaper,
    scanner::scan,
    thumbnail::{Thumb, ThumbSize, ensure_thumbnail, nearest_pending, prune},
};

// NOTE: Helper function to create a wallpaper with a given width and height in the specific dir.
fn wallpaper_with(dir: &Path, w: u32, h: u32) -> Wallpaper {
    image::RgbImage::from_pixel(w, h, image::Rgb([200, 60, 60]))
        .save(dir.join("a.png"))
        .unwrap();
    scan(&[dir.into()]).remove(0)
}

// NOTE: Helper function to create and write empty contents
fn touch(dir: &Path, name: &str) {
    fs::write(dir.join(name), b"").unwrap();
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

#[test]
fn prune_stale() {
    let cache = tempdir().unwrap();
    let own = "a-slide-1360.jpg";
    let keep = HashSet::new();

    touch(cache.path(), own);

    assert_eq!(prune(cache.path(), &keep).unwrap(), 1);
    assert!(!cache.path().join(own).exists());
}

#[test]
fn prune_own_temp() {
    let cache = tempdir().unwrap();
    let own = format!("x-slide-1360.jpg.{}-0.tmp.jpg", std::process::id());
    let keep = HashSet::new();

    touch(cache.path(), &own);

    assert_eq!(prune(cache.path(), &keep).unwrap(), 0);
    assert!(cache.path().join(own).exists());
}

#[test]
fn prune_keep_live() {
    let cache = tempdir().unwrap();
    let own = "a-slide-1360.jpg";
    let keep = HashSet::from([own.to_string()]);

    touch(cache.path(), own);

    assert_eq!(prune(cache.path(), &keep).unwrap(), 0);
    assert!(cache.path().join(own).exists());
}

#[test]
fn prune_other_pid_temp() {
    let cache = tempdir().unwrap();
    let other = "x-slide-1360.jpg.1-0.tmp.jpg";
    let keep = HashSet::new();

    touch(cache.path(), other);

    assert_eq!(prune(cache.path(), &keep).unwrap(), 1);
    assert!(!cache.path().join(other).exists());
}

#[test]
fn prune_ignore_other_files() {
    let cache = tempdir().unwrap();
    let other = "other.txt";
    let keep = HashSet::new();

    touch(cache.path(), other);

    assert_eq!(prune(cache.path(), &keep).unwrap(), 0);
    assert!(cache.path().join(other).exists());
}

#[test]
fn prune_empty() {
    let cache = tempdir().unwrap();
    let keep = HashSet::new();

    // NOTE: No files creation

    assert_eq!(prune(cache.path(), &keep).unwrap(), 0);
}

#[test]
fn nearest_selected_itself() {
    let thumbs = [
        Thumb::Pending,
        Thumb::Pending,
        Thumb::Pending,
        Thumb::Failed,
        Thumb::Pending,
    ];
    assert_eq!(nearest_pending(&thumbs, 2), Some(2));
}

#[test]
fn nearest_skips_in_progress() {
    let thumbs = [Thumb::Pending, Thumb::InProgress, Thumb::InProgress];

    assert_eq!(nearest_pending(&thumbs, 2), Some(0));
}

#[test]
fn nearest_skips_done() {
    let thumbs = [
        Thumb::Pending,
        Thumb::Pending,
        Thumb::Ready("a.jpg".into()),
        Thumb::Failed,
        Thumb::Pending,
    ];

    assert_eq!(nearest_pending(&thumbs, 2), Some(1));
}

#[test]
fn nearest_tie_goes_left() {
    let thumbs = [
        Thumb::Pending,
        Thumb::Ready("a.jpg".into()),
        Thumb::Ready("b.jpg".into()),
        Thumb::Ready("c.jpg".into()),
        Thumb::Pending,
    ];

    assert_eq!(nearest_pending(&thumbs, 2), Some(0));
}

#[test]
fn nearest_all_done() {
    let thumbs = [Thumb::Ready("a.jpg".into()), Thumb::Failed];

    assert_eq!(nearest_pending(&thumbs, 0), None);
}

#[test]
fn nearest_empty() {
    assert_eq!(nearest_pending(&[], 0), None);
}
