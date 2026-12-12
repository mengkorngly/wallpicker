use futures::StreamExt;
use global_hotkey::{
    GlobalHotKeyEvent, GlobalHotKeyManager, HotKeyState, Result,
    hotkey::{Code, HotKey, Modifiers},
};
use gpui::{App, Global};

use crate::app::toggle_picker;

struct HotKeys {
    manager: GlobalHotKeyManager,
    current: HotKey,
}
impl Global for HotKeys {}

/// Register the app's global hotkey
pub fn register(cx: &mut App, hotkey: HotKey) -> Result<()> {
    let manager = GlobalHotKeyManager::new()?;

    manager.register(hotkey)?;

    cx.set_global(HotKeys {
        manager,
        current: hotkey,
    });

    let (sender, mut receiver) = futures::channel::mpsc::unbounded::<()>();

    GlobalHotKeyEvent::set_event_handler(Some(move |event: GlobalHotKeyEvent| {
        if event.state == HotKeyState::Pressed {
            let _ = sender.unbounded_send(());
        }
    }));

    cx.spawn(async move |cx| {
        while receiver.next().await.is_some() {
            if cx.update(toggle_picker).is_err() {
                break;
            }
        }
    })
    .detach();

    Ok(())
}

/// Swap the global hotkey.
/// The old one stays active if `new` can't be registered.
pub fn replace(cx: &mut App, new: HotKey) -> Result<()> {
    let hotkeys = cx.global_mut::<HotKeys>();

    if new == hotkeys.current {
        return Ok(());
    }

    hotkeys.manager.register(new)?;
    if let Err(e) = hotkeys.manager.unregister(hotkeys.current) {
        log::warn!("Could not unregister {}: {e}", hotkeys.current);
    }

    hotkeys.current = new;
    Ok(())
}

/// ⚡️ Default hotkey `⌃⌥⌘W`
pub fn default_hotkey() -> HotKey {
    HotKey::new(
        Some(Modifiers::CONTROL | Modifiers::ALT | Modifiers::META),
        Code::KeyW,
    )
}
