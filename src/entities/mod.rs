use gpui::Global;

use crate::config::Config;

pub struct AppState {
    pub config: Config,
    pub is_fallback: bool,
}

impl Global for AppState {}
