use std::path::PathBuf;

#[derive(Debug, Clone, Hash, PartialEq, Eq)]
pub struct WallpaperId(pub PathBuf);

#[derive(Debug, Clone)]
pub struct Wallpaper {
    pub id: WallpaperId,
    pub path: PathBuf,
    pub name: String,
}
