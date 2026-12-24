use std::path::PathBuf;

use gpui::Global;

use crate::config::Config;

pub struct AppState {
    pub config: Config,
    pub is_fallback: bool,
    /// The last wallpaper applied since launch
    pub last_wallpaper: Option<PathBuf>,
}

impl Global for AppState {}
