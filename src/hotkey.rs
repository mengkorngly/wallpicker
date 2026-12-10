use futures::StreamExt;
use global_hotkey::{
    GlobalHotKeyEvent, GlobalHotKeyManager, HotKeyState, Result,
    hotkey::{Code, HotKey, Modifiers},
};
use gpui::{App, Global};

use crate::app::toggle_picker;

struct HotKeys {
    _manager: GlobalHotKeyManager,
}
impl Global for HotKeys {}

/// Register the app's global hotkey
pub fn register(cx: &mut App, hotkey: HotKey) -> Result<()> {
    let manager = GlobalHotKeyManager::new()?;

    manager.register(hotkey)?;

    cx.set_global(HotKeys { _manager: manager });

    let (sender, mut receiver) = futures::channel::mpsc::unbounded::<()>();
    let id = hotkey.id();

    GlobalHotKeyEvent::set_event_handler(Some(move |event: GlobalHotKeyEvent| {
        if event.id == id && event.state == HotKeyState::Pressed {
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

/// ⚡️ Default hotkey `⌃⌥⌘W`
pub fn default_hotkey() -> HotKey {
    HotKey::new(
        Some(Modifiers::CONTROL | Modifiers::ALT | Modifiers::META),
        Code::KeyW,
    )
}
