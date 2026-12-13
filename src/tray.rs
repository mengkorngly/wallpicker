use futures::stream::StreamExt;
use global_hotkey::hotkey::HotKey;
use gpui::{App, Global};
use std::sync::Arc;
use tray_icon::{
    Icon, TrayIcon, TrayIconBuilder,
    menu::{
        CheckMenuItem, Menu, MenuEvent, MenuId, MenuItem, PredefinedMenuItem,
        accelerator::Accelerator,
    },
};

use crate::{
    app::toggle_picker,
    config::Config,
    platform::{launch_at_login, set_launch_at_login},
};

struct Tray {
    _icon: TrayIcon,
    open: MenuItem,
}
impl Global for Tray {}

pub fn install(cx: &mut App, hotkey: HotKey) -> tray_icon::Result<()> {
    let accel = hotkey.into_string().parse::<Accelerator>().ok();

    let open = MenuItem::new("Open Picker", true, accel);
    let config = MenuItem::new("Open Config", true, None);
    let reload = MenuItem::new("Reload Config", true, None);
    let login = CheckMenuItem::new("Launch at Login", true, launch_at_login(), None);
    let sep = PredefinedMenuItem::separator();
    let quit = MenuItem::new("Quit Wallpicker", true, None);

    let menu = Menu::with_items(&[&open, &config, &reload, &login, &sep, &quit])
        .expect("a new menu accepts new items");

    let tray = TrayIconBuilder::new()
        .with_menu(Box::new(menu))
        .with_icon_templated(load_icon())
        .with_tooltip("Wallpicker")
        .build()?;

    let (sender, mut receiver) = futures::channel::mpsc::unbounded::<MenuId>();

    let open_id = open.id().clone();
    let config_id = config.id().clone();
    let login_id = login.id().clone();
    let reload_id = reload.id().clone();
    let quit_id = quit.id().clone();

    cx.set_global(Tray { _icon: tray, open });

    MenuEvent::set_event_handler(Some(Arc::new(move |e| {
        let _ = sender.unbounded_send(e.id);
    })));

    cx.spawn(async move |cx| {
        while let Some(id) = receiver.next().await {
            let handled = cx.update(|cx| {
                if id == open_id {
                    toggle_picker(cx);
                } else if id == config_id {
                    Config::open();
                } else if id == login_id {
                    toggle_launch_at_login(&login);
                } else if id == reload_id {
                    crate::app::reload(cx);
                } else if id == quit_id {
                    cx.quit();
                }
            });

            if handled.is_err() {
                break;
            }
        }
    })
    .detach();

    Ok(())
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
