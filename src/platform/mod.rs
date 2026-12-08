#[cfg(target_os = "macos")]
mod macos;

#[cfg(target_os = "macos")]
pub use macos::{cover_menu_bar, hide_from_dock, set_wallpaper};

#[cfg(not(target_os = "macos"))]
compile_error!("wallpicker currently supports macOS only");
