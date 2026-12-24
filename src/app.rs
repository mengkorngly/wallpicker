use std::path::Path;

use global_hotkey::hotkey::HotKey;
use gpui::{
    App, AppContext, KeyBinding, Window, WindowBackgroundAppearance, WindowBounds, WindowKind,
    WindowOptions,
};

use crate::{
    config::Config,
    entities::AppState,
    hotkey,
    platform::{cover_menu_bar, hide_from_dock, set_wallpaper},
    tray,
    views::{action::*, root::RootView},
};

pub fn run() -> std::io::Result<()> {
    let app = gpui_platform::application();

    // Launching "Wallpicker" again while it runs, sends a reopen event instead of starting a second copy.
    app.on_reopen(|cx| {
        if cx.windows().is_empty() {
            open_picker(cx);
        }
    });

    app.run(|cx: &mut App| {
        let (config, config_problem) = match Config::load() {
            Ok(config) => (config, None),
            Err(e) => {
                log::error!("{e}, using the default config");
                (Config::fallback(), Some(e.summary()))
            }
        };

        let hotkey = config.hotkey;

        log::info!(
            "version: {}, folders: {}, hotkey: {hotkey}",
            env!("CARGO_PKG_VERSION"),
            config.folders.len()
        );

        cx.set_global(AppState {
            config,
            is_fallback: config_problem.is_some(),
        });
        cx.on_action(|_: &Quit, cx| cx.quit());

        cx.bind_keys([
            // everywhere
            KeyBinding::new("cmd-q", Quit, None),
            KeyBinding::new("left", Prev, None),
            KeyBinding::new("right", Next, None),
            KeyBinding::new("enter", Enter, None),
            // browsing: letters are shortcuts
            KeyBinding::new("escape", Dismiss, Some("Picker")),
            KeyBinding::new("q", Dismiss, Some("Picker")),
            KeyBinding::new("h", Prev, Some("Picker")),
            KeyBinding::new("l", Next, Some("Picker")),
            KeyBinding::new("s", StartSearch, Some("Picker")),
            // searching: letters are typed
            KeyBinding::new("escape", ExitSearch, Some("Search")),
        ]);

        if let Err(e) = hotkey::install(cx) {
            log::error!("Could not listen for hotkey: {e}");

            cx.quit();
            return;
        }

        if let Err(e) = tray::install(cx) {
            log::warn!("Could not install menu bar icon: {e}");
        }

        let hotkey_problem = use_hotkey(cx, hotkey);
        tray::set_problem(cx, config_problem.or(hotkey_problem));

        hide_from_dock();
        log::info!("ready");
    });

    Ok(())
}

pub fn reload(cx: &mut App) {
    let config = match Config::load() {
        Ok(config) => config,
        Err(e) => {
            log::warn!("Config not reloaded, keeping the previous one: {e}");
            tray::set_problem(cx, Some(e.summary()));
            return;
        }
    };

    let problem = use_hotkey(cx, config.hotkey);
    tray::set_problem(cx, problem);

    cx.set_global(AppState {
        config,
        is_fallback: false,
    });
}

/// Switch to `hotkey`, or say why that didn't work.
/// The previous hotkey stays active on failure.
fn use_hotkey(cx: &mut App, hotkey: HotKey) -> Option<String> {
    match hotkey::replace(cx, hotkey) {
        Ok(()) => {
            tray::set_hotkey(cx, hotkey);
            None
        }
        Err(e) => {
            log::warn!("Could not register {hotkey}: {e}");
            Some(format!("Could not use the shortcut {hotkey}"))
        }
    }
}

fn open_picker(cx: &mut App) {
    reload(cx);

    cx.activate(true);

    let bounds = cx
        .primary_display()
        .map(|display| display.bounds())
        .expect("No primary display!");

    let task = cx.open_window(
        WindowOptions {
            titlebar: None,
            kind: WindowKind::PopUp,
            focus: true,
            is_movable: false,
            is_resizable: false,
            window_bounds: Some(WindowBounds::Windowed(bounds)),
            window_background: WindowBackgroundAppearance::Transparent,
            ..WindowOptions::default()
        },
        |window, cx| {
            cover_menu_bar(window, cx);

            cx.new(|cx| RootView::new(window, cx))
        },
    );

    cx.spawn(async move |_| {
        if let Err(e) = task.await {
            log::error!("Could not open the picker: {e}");
        }
    })
    .detach();
}

pub fn toggle_picker(cx: &mut App) {
    if let Some(handle) = cx.windows().first().copied() {
        handle
            .update(cx, |_, window, cx| {
                close_picker(window, cx);
            })
            .ok();
        return;
    }
    open_picker(cx);
}

pub fn close_picker(window: &mut Window, cx: &mut App) {
    window.remove_window();
    // hide after gpui has closed the window
    cx.spawn(async move |cx| cx.update(|cx| cx.hide())).detach();
}

/// Set the wallpaper on every screen
/// The picker and the tray both go through here.
pub fn apply_wallpaper(path: &Path) {
    match set_wallpaper(path) {
        Ok(()) => log::info!("New wallpaper set: {}", path.display()),
        Err(e) => log::error!("Could not set wallpaper: {e}"),
    }
}
