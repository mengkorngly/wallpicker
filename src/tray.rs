use futures::stream::StreamExt;
use global_hotkey::hotkey::HotKey;
use gpui::{App, Global};
use std::{collections::HashMap, path::PathBuf, sync::Arc};
use tray_icon::{
    Icon, TrayIcon, TrayIconBuilder,
    menu::{
        CheckMenuItem, Menu, MenuEvent, MenuId, MenuItem, PredefinedMenuItem, Submenu,
        accelerator::Accelerator,
    },
};

use crate::{
    app::{apply_wallpaper, random_wallpaper, reload, toggle_picker},
    config::Config,
    entities::AppState,
    logging,
    platform::{launch_at_login, set_launch_at_login, show_about},
};

#[derive(Debug, Clone, PartialEq, Eq)]
enum TrayAction {
    OpenPicker,
    RandomWallpaper,
    ApplyRecent(PathBuf),
    OpenConfig,
    ReloadConfig,
    OpenLogs,
    ToggleLaunchAtLogin,
    About,
    Quit,
}

struct Tray {
    _icon: TrayIcon,
    open: MenuItem,
    login: CheckMenuItem,
    actions: HashMap<MenuId, TrayAction>,
    menu: Menu,
    /// Only in `menu` while there is a problem to show
    problem: MenuItem,
    recent: Submenu,
}

impl Global for Tray {}

/// max length of text in the menu
pub const MENU_TEXT_MAX: usize = 40;

/// Shorten `text` in the menu item, and keep its `&`s.
pub fn menu_text(text: &str) -> String {
    let short = if text.chars().count() <= MENU_TEXT_MAX {
        text.to_string()
    } else {
        text.chars().take(MENU_TEXT_MAX - 1).chain(['…']).collect()
    };

    // a single `&` marks a keyboard shortcut and isn't shown!
    short.replace('&', "&&")
}

pub fn install(cx: &mut App) -> tray_icon::Result<()> {
    let open = MenuItem::new("Open Picker", true, None);
    let random = MenuItem::new("Random Wallpaper", true, None);
    let recent = Submenu::new("Recent Wallpapers", false);
    let config = MenuItem::new("Open Config", true, None);
    let reload_config = MenuItem::new("Reload Config", true, None);
    let login = CheckMenuItem::new("Launch at Login", true, launch_at_login(), None);
    let sep = PredefinedMenuItem::separator();
    let quit = MenuItem::new("Quit Wallpicker", true, None);
    let logs = MenuItem::new("Open Logs", true, None);
    let about = MenuItem::new("About Wallpicker", true, None);

    let menu = Menu::with_items(&[
        &open,
        &random,
        &recent,
        &config,
        &reload_config,
        &logs,
        &login,
        &sep,
        &about,
        &quit,
    ])
    .expect("a new menu accepts new items");

    let tray = TrayIconBuilder::new()
        .with_menu(Box::new(menu.clone()))
        .with_icon_templated(load_icon())
        .with_tooltip("Wallpicker")
        .build()?;

    let (sender, mut receiver) = futures::channel::mpsc::unbounded::<MenuId>();

    let problem = MenuItem::new("", true, None);
    let items = [
        (open.id(), TrayAction::OpenPicker),
        (random.id(), TrayAction::RandomWallpaper),
        (config.id(), TrayAction::OpenConfig),
        (problem.id(), TrayAction::OpenConfig),
        (login.id(), TrayAction::ToggleLaunchAtLogin),
        (logs.id(), TrayAction::OpenLogs),
        (about.id(), TrayAction::About),
        (reload_config.id(), TrayAction::ReloadConfig),
        (quit.id(), TrayAction::Quit),
    ];

    let count = items.len();
    let actions: HashMap<_, _> = items
        .into_iter()
        .map(|(id, action)| (id.clone(), action))
        .collect();

    assert_eq!(actions.len(), count, "menu ids must be unique");

    cx.set_global(Tray {
        _icon: tray,
        open,
        login,
        actions,
        menu,
        problem,
        recent,
    });

    MenuEvent::set_event_handler(Some(Arc::new(move |e| {
        let _ = sender.unbounded_send(e.id);
    })));

    cx.spawn(async move |cx| {
        while let Some(id) = receiver.next().await {
            cx.update(|cx| handle_click(cx, &id));
        }
    })
    .detach();

    Ok(())
}

fn handle_click(cx: &mut App, id: &MenuId) {
    let tray = cx.global::<Tray>();

    let Some(action) = tray.actions.get(id).cloned() else {
        log::warn!("Menu item without an action: {id:?}");
        return;
    };

    match action {
        TrayAction::OpenPicker => toggle_picker(cx),
        TrayAction::RandomWallpaper => random_wallpaper(cx),
        TrayAction::OpenConfig => Config::open(),
        TrayAction::ReloadConfig => reload(cx),
        TrayAction::ApplyRecent(p) => apply_wallpaper(cx, &p),
        TrayAction::ToggleLaunchAtLogin => toggle_launch_at_login(&tray.login),
        TrayAction::OpenLogs => logging::open(),
        TrayAction::About => about(cx),
        TrayAction::Quit => cx.quit(),
    }
}

fn about(cx: &App) {
    // Without a Dock icon, the window would open behind the other apps.
    cx.activate(true);

    show_about(
        "Wallpicker",
        env!("CARGO_PKG_VERSION"),
        env!("CARGO_PKG_REPOSITORY"),
    );
}

fn toggle_launch_at_login(item: &CheckMenuItem) {
    let enable = !launch_at_login();
    if let Err(e) = set_launch_at_login(enable) {
        log::error!(
            "Could not {} launch at login: {e}",
            if enable { "enable" } else { "disable" }
        )
    }
    item.set_checked(launch_at_login());
}

fn load_icon() -> Icon {
    let decoder = png::Decoder::new(std::io::Cursor::new(include_bytes!("../assets/tray.png")));

    let mut reader = decoder.read_info().expect("tray.png is a valid PNG");
    let mut rgba = vec![0; reader.output_buffer_size().expect("tray.png size")];

    let info = reader.next_frame(&mut rgba).expect("tray.png decodes");

    Icon::from_rgba(rgba, info.width, info.height).expect("tray.png is RGBA")
}

pub fn set_hotkey(cx: &App, hotkey: HotKey) {
    let Some(tray) = cx.try_global::<Tray>() else {
        return;
    };

    let accel = hotkey.into_string().parse::<Accelerator>().ok();

    if let Err(e) = tray.open.set_accelerator(accel) {
        log::warn!("Could not update menu shortcut: {e}");
    }
}

pub fn set_problem(cx: &mut App, problem: Option<String>) {
    let Some(tray) = cx.try_global::<Tray>() else {
        return;
    };

    let shown = tray
        .menu
        .items()
        .iter()
        .any(|item| item.id() == tray.problem.id());

    let result = match problem {
        Some(text) => {
            tray.problem.set_text(format!("⚠️ {}", menu_text(&text)));
            if shown { Ok(()) } else { tray.menu.insert(&tray.problem, 0) }
        }
        None if shown => tray.menu.remove(&tray.problem),
        None => Ok(()),
    };

    if let Err(e) = result {
        log::warn!("Could not update the problem in the menu: {e}");
    }
}

/// Rebuild the recent wallpapers submenu from the history
pub fn update_recent(cx: &mut App) {
    if !cx.has_global::<Tray>() {
        return;
    }

    // missing files stay in the history: their drive may only be unplugged
    let paths: Vec<PathBuf> = cx
        .global::<AppState>()
        .history
        .paths()
        .iter()
        .filter(|p| p.is_file())
        .cloned()
        .collect();

    let tray = cx.global_mut::<Tray>();

    while tray.recent.remove_at(0).is_some() {}

    tray.actions
        .retain(|_, action| !matches!(action, TrayAction::ApplyRecent(_)));

    tray.recent.set_enabled(!paths.is_empty());

    for path in paths {
        let name = path.file_stem().unwrap_or_default().to_string_lossy();
        let item = MenuItem::new(menu_text(&name), true, None);

        if let Err(e) = tray.recent.append(&item) {
            log::warn!("Could not add recent wallpaper to the menu: {e}");
            continue;
        }

        tray.actions
            .insert(item.id().clone(), TrayAction::ApplyRecent(path));
    }
}
