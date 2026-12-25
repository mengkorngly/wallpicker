use gpui::Global;

use crate::{config::Config, wallpaper::history::History};

pub struct AppState {
    pub config: Config,
    pub is_fallback: bool,
    pub history: History,
}

impl Global for AppState {}
