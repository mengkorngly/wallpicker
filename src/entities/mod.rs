use gpui::Global;

use crate::config::Config;

pub struct AppState {
    pub config: Config,
}

impl Global for AppState {}
