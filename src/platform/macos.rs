use objc2::MainThreadMarker;
use objc2_app_kit::{
    NSApplication, NSApplicationActivationPolicy, NSScreen, NSView, NSWindowStyleMask, NSWorkspace,
};
use objc2_foundation::{NSDictionary, NSString, NSURL};
use objc2_service_management::{SMAppService, SMAppServiceStatus};
use raw_window_handle::{HasWindowHandle, RawWindowHandle};
use std::{io, path::Path};

pub fn set_wallpaper(path: &Path) -> io::Result<()> {
    let mtm = MainThreadMarker::new().expect("set_wallpaper must run on the main thread!");

    let url = NSURL::fileURLWithPath(&NSString::from_str(&path.to_string_lossy()));
    let workspace = NSWorkspace::sharedWorkspace();
    let options = NSDictionary::new();

    for screen in NSScreen::screens(mtm) {
        // SAFETY: `options` is empty, so it holds no values of the wrong type.
        unsafe { workspace.setDesktopImageURL_forScreen_options_error(&url, &screen, &options) }
            .map_err(|e| io::Error::other(e.localizedDescription().to_string()))?;
    }
    Ok(())
}

/// Whether macOS starts the app at login
pub fn launch_at_login() -> bool {
    // SAFETY: no preconditions
    // The bindings are `unsafe` only because they're unaudited.
    let service = unsafe { SMAppService::mainAppService() };
    let status = unsafe { service.status() };

    status == SMAppServiceStatus::Enabled
}

/// Register or unregister the app as a login item
pub fn set_launch_at_login(enable: bool) -> io::Result<()> {
    // SAFETY: no preconditions; same as `launch_at_login`
    let service = unsafe { SMAppService::mainAppService() };

    let result = unsafe {
        match enable {
            false => service.unregisterAndReturnError(),
            true => service.registerAndReturnError(),
        }
    };

    result.map_err(|e| io::Error::other(e.localizedDescription().to_string()))?;

    // Registered, but the user switched it off in System Settings
    if enable && unsafe { service.status() } == SMAppServiceStatus::RequiresApproval {
        log::warn!("Launch at login needs approval in System Settings -> Login Items");

        unsafe { SMAppService::openSystemSettingsLoginItems() };
    }

    Ok(())
}

pub fn cover_menu_bar(window: &gpui::Window, cx: &mut gpui::App) {
    let handle = HasWindowHandle::window_handle(window).expect("Window handle");

    let RawWindowHandle::AppKit(appkit) = handle.as_raw() else {
        unreachable!("not an AppKit window!")
    };

    let view_ptr = appkit.ns_view.as_ptr().cast::<NSView>();

    // SAFETY: gpui calls the `open_window` closure on the main thread, and
    // `ns_view` is this window's content view, alive as long as the window.
    let view: &NSView = unsafe { &*view_ptr };

    let ns_window = view.window().expect("No NSWindow in content view");

    // resize after gpui is done opening the window
    cx.spawn(async move |_| {
        ns_window.setStyleMask(ns_window.styleMask() & !NSWindowStyleMask::Titled);

        let screen = ns_window.screen().expect("NSWindow has no screen");

        ns_window.setFrame_display(screen.frame(), true);
    })
    .detach();
}

/// Hide the app from showing in the dock
pub fn hide_from_dock() {
    let mtm = MainThreadMarker::new().expect("hide_from_dock must run on the main thread");

    NSApplication::sharedApplication(mtm)
        .setActivationPolicy(NSApplicationActivationPolicy::Accessory);
}
