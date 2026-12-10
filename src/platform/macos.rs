use objc2::MainThreadMarker;
use objc2_app_kit::{
    NSApplication, NSApplicationActivationPolicy, NSScreen, NSView, NSWindowStyleMask, NSWorkspace,
};
use objc2_foundation::{NSDictionary, NSString, NSURL};
use raw_window_handle::{HasWindowHandle, RawWindowHandle};
use std::{io, path::Path, process::Command};

pub fn set_wallpaper(path: &Path) -> io::Result<()> {
    let mtm = MainThreadMarker::new()
        .ok_or_else(|| "Must be called from the main thread".to_string())
        .unwrap();

    let ns_path = NSString::from_str(&path.display().to_string());
    let url = NSURL::fileURLWithPath(&ns_path);

    let screens = NSScreen::screens(mtm);
    let workspace = NSWorkspace::sharedWorkspace();
    let options = NSDictionary::new();

    for screen in screens {
        unsafe {
            let _ = workspace
                .setDesktopImageURL_forScreen_options_error(&url, &screen, &options)
                .map_err(|e| e.localizedDescription().to_string());
        }
    }
    Ok(())
}

// pub fn set_wallpaper(path: &Path) -> io::Result<()> {
//     const SET_PICTURE: &str = r#"tell application "System Events" to tell every desktop to set picture to (item 1 of argv)"#;
//
//     let output = Command::new("/usr/bin/osascript")
//         .args([
//             "-e",
//             "on run argv",
//             "-e",
//             SET_PICTURE,
//             "-e",
//             "end run",
//             "--",
//         ])
//         .arg(path)
//         .output()?;
//
//     if !output.status.success() {
//         return Err(io::Error::other(
//             String::from_utf8_lossy(&output.stderr).trim(),
//         ));
//     }
//     Ok(())
// }

pub fn cover_menu_bar(window: &gpui::Window) {
    let handle = HasWindowHandle::window_handle(window).expect("Window handle");

    let RawWindowHandle::AppKit(appkit) = handle.as_raw() else {
        unreachable!("not an AppKit window!")
    };

    let view_ptr = appkit.ns_view.as_ptr().cast::<NSView>();

    // SAFETY: gpui calls the `open_window` closure on the main thread, and
    // `ns_view` is this window's content view, alive as long as the window.
    let view: &NSView = unsafe { &*view_ptr };

    let ns_window = view.window().expect("No NSWindow in content view");

    ns_window.setStyleMask(ns_window.styleMask() & !NSWindowStyleMask::Titled);

    let screen = ns_window.screen().expect("NSWindow has no screen");

    ns_window.setFrame_display(screen.frame(), true);
}

/// Hide the app from showing in the dock
pub fn hide_from_dock() {
    let mtm = MainThreadMarker::new().expect("hide_from_dock must run on the main thread");

    NSApplication::sharedApplication(mtm)
        .setActivationPolicy(NSApplicationActivationPolicy::Accessory);
}
