use objc2::{MainThreadMarker, runtime::AnyObject};
use objc2_app_kit::{
    NSAboutPanelOptionApplicationName, NSAboutPanelOptionApplicationVersion,
    NSAboutPanelOptionCredits, NSAboutPanelOptionVersion, NSApplication,
    NSApplicationActivationPolicy, NSLinkAttributeName, NSMutableParagraphStyle,
    NSParagraphStyleAttributeName, NSScreen, NSTextAlignment, NSView, NSWindowStyleMask,
    NSWorkspace,
};
use objc2_foundation::{
    NSAttributedString, NSDictionary, NSNumber, NSString, NSURL, NSURLIsPackageKey,
};
use objc2_service_management::{SMAppService, SMAppServiceStatus};
use raw_window_handle::{HasWindowHandle, RawWindowHandle};
use std::{io, path::Path, process::Command};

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

/// Write a JPEG of `src` to `out`, with its longest side `max_px` long.
pub fn make_thumbnail(src: &Path, out: &Path, max_px: u32) -> io::Result<()> {
    let output = Command::new("/usr/bin/sips")
        .args(["-s", "format", "jpeg", "-s", "formatOptions", "80", "-Z"])
        .arg(max_px.to_string())
        .arg(src)
        .arg("--out")
        .arg(out)
        .output()?;

    // Don't trust the exit code alone: the file must be there too.
    if !output.status.success() || !out.exists() {
        return Err(io::Error::other(String::from_utf8_lossy(&output.stderr)));
    }

    Ok(())
}

/// Whether Finder shows this folder as a single file, like an app or a Photos library
pub fn is_package(folder: &Path) -> bool {
    let url = NSURL::fileURLWithPath(&NSString::from_str(&folder.to_string_lossy()));
    let mut value = None;

    // SAFETY: the value of this key is an NSNumber, and that's checked below.
    let result = unsafe { url.getResourceValue_forKey_error(&mut value, NSURLIsPackageKey) };

    if let Err(e) = result {
        log::warn!("Could not check {}: {e}", folder.display());
        return false;
    }

    value
        .and_then(|v| v.downcast::<NSNumber>().ok())
        .is_some_and(|n| n.boolValue())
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

/// Show the standard About window, with a clickable `link`
pub fn show_about(name: &str, version: &str, link: &str) {
    let mtm = MainThreadMarker::new().expect("show_about must run on the main thread!");

    let link_text = NSString::from_str(link);
    let url = NSURL::URLWithString(&link_text).expect("the About link is a valid URL");

    let centered = NSMutableParagraphStyle::new();
    centered.setAlignment(NSTextAlignment::Center);

    // SAFETY: the keys are constants from AppKit.
    let keys = unsafe { [NSLinkAttributeName, NSParagraphStyleAttributeName] };
    let values: [&AnyObject; 2] = [&url, &centered];
    let attributes = NSDictionary::from_slices(&keys, &values);

    // SAFETY: a link takes an NSURL, a paragraph style an NSParagraphStyle
    let credits = unsafe { NSAttributedString::new_with_attributes(&link_text, &attributes) };

    // SAFETY: the keys are constants from AppKit.
    let keys = unsafe {
        [
            NSAboutPanelOptionApplicationName,
            NSAboutPanelOptionApplicationVersion,
            NSAboutPanelOptionVersion,
            NSAboutPanelOptionCredits,
        ]
    };
    let name = NSString::from_str(name);
    let version = NSString::from_str(version);

    // Empty, or the build number is shown in brackets after the version.
    let build = NSString::new();
    let values: [&AnyObject; 4] = [&name, &version, &build, &credits];
    let options = NSDictionary::from_slices(&keys, &values);

    // SAFETY: the credits are an NSAttributedString, the others are NSString.
    unsafe {
        NSApplication::sharedApplication(mtm).orderFrontStandardAboutPanelWithOptions(&options);
    };
}
