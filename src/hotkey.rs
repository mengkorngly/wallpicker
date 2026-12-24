use futures::StreamExt;
use global_hotkey::{
    GlobalHotKeyEvent, GlobalHotKeyManager, HotKeyState, Result,
    hotkey::{Code, HotKey, Modifiers},
};
use gpui::{App, Global};

use crate::app::toggle_picker;

struct HotKeys {
    manager: GlobalHotKeyManager,
    /// `None` until a hotkey could be registered
    current: Option<HotKey>,
}
impl Global for HotKeys {}

/// Start listening for global hotkeys. Call `replace` to register one.
pub fn install(cx: &mut App) -> Result<()> {
    let manager = GlobalHotKeyManager::new()?;

    cx.set_global(HotKeys {
        manager,
        current: None,
    });

    let (sender, mut receiver) = futures::channel::mpsc::unbounded::<()>();

    GlobalHotKeyEvent::set_event_handler(Some(move |event: GlobalHotKeyEvent| {
        if event.state == HotKeyState::Pressed {
            let _ = sender.unbounded_send(());
        }
    }));

    cx.spawn(async move |cx| {
        while receiver.next().await.is_some() {
            cx.update(toggle_picker);
        }
    })
    .detach();

    Ok(())
}

/// Swap the global hotkey.
/// The old one stays active if `new` can't be registered.
pub fn replace(cx: &mut App, new: HotKey) -> Result<()> {
    let hotkeys = cx.global_mut::<HotKeys>();

    if hotkeys.current == Some(new) {
        return Ok(());
    }

    hotkeys.manager.register(new)?;
    log::info!("hotkey: {new}");

    if let Some(old) = hotkeys.current.replace(new)
        && let Err(e) = hotkeys.manager.unregister(old)
    {
        log::warn!("Could not unregister {old}: {e}");
    }

    Ok(())
}

/// ⚡️ Default hotkey `⌃⌥⌘W`
pub fn default_hotkey() -> HotKey {
    HotKey::new(
        Some(Modifiers::CONTROL | Modifiers::ALT | Modifiers::META),
        Code::KeyW,
    )
}
