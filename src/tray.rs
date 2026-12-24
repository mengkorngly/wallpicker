use futures::stream::StreamExt;
use global_hotkey::hotkey::HotKey;
use gpui::{App, Global};
use std::{collections::HashMap, sync::Arc};
use tray_icon::{
    Icon, TrayIcon, TrayIconBuilder,
    menu::{
        CheckMenuItem, Menu, MenuEvent, MenuId, MenuItem, PredefinedMenuItem,
        accelerator::Accelerator,
    },
};

use crate::{
    app::{random_wallpaper, reload, toggle_picker},
    config::Config,
    platform::{launch_at_login, set_launch_at_login},
};

#[derive(Debug, Clone, PartialEq, Eq)]
enum TrayAction {
    OpenPicker,
    RandomWallpaper,
    OpenConfig,
    ReloadConfig,
    ToggleLaunchAtLogin,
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
}

impl Global for Tray {}

pub fn install(cx: &mut App) -> tray_icon::Result<()> {
    let open = MenuItem::new("Open Picker", true, None);
    let random = MenuItem::new("Random Wallpaper", true, None);
    let config = MenuItem::new("Open Config", true, None);
    let reload_config = MenuItem::new("Reload Config", true, None);
    let login = CheckMenuItem::new("Launch at Login", true, launch_at_login(), None);
    let sep = PredefinedMenuItem::separator();
    let quit = MenuItem::new("Quit Wallpicker", true, None);

    let menu = Menu::with_items(&[&open, &random, &config, &reload_config, &login, &sep, &quit])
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
        TrayAction::ToggleLaunchAtLogin => toggle_launch_at_login(&tray.login),
        TrayAction::Quit => cx.quit(),
    }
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
            tray.problem.set_text(format!("⚠️ {text}"));
            if shown { Ok(()) } else { tray.menu.insert(&tray.problem, 0) }
        }
        None if shown => tray.menu.remove(&tray.problem),
        None => Ok(()),
    };

    if let Err(e) = result {
        log::warn!("Could not update the problem in the menu: {e}");
    }
}
