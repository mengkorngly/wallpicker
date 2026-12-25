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
    wallpaper::{history::History, random::pick, scanner::scan},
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
            history: History::load(&History::path()),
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
        tray::update_recent(cx);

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

    let state = cx.global_mut::<AppState>();
    state.is_fallback = false;
    state.config = config;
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
pub fn apply_wallpaper(cx: &mut App, path: &Path) {
    if !path.is_file() {
        log::error!("Wallpaper is missing: {}", path.display());
        tray::update_recent(cx);

        return;
    }

    if let Err(e) = set_wallpaper(path) {
        log::error!("Could not set wallpaper: {e}");
        return;
    }

    log::info!("New wallpaper set: {}", path.display());

    let history = &mut cx.global_mut::<AppState>().history;
    history.push(path.to_path_buf());

    if let Err(e) = history.save(&History::path()) {
        log::warn!("Could not save the history: {e}");
    }

    tray::update_recent(cx);
}

/// Apply a random wallpaper from the configured folders
pub fn random_wallpaper(cx: &mut App) {
    // pick up the config changes.
    reload(cx);

    let dirs = cx.global::<AppState>().config.folders.clone();

    cx.spawn(async move |cx| {
        let wallpapers = cx.background_spawn(async move { scan(&dirs) }).await;

        cx.update(|cx| {
            // Read after the scan, so quick clicks don't repeat a wallpaper.
            let last = cx.global::<AppState>().history.last();

            match pick(&wallpapers, last, &mut fastrand::Rng::new()) {
                Some(wallpaper) => apply_wallpaper(cx, &wallpaper.path),
                None => log::warn!("No wallpapers found, nothing to pick from!"),
            };
        })
    })
    .detach();
}
