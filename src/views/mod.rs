pub mod carousel;
pub mod root;

use std::io;

use gpui::{
    App, AppContext, Application, KeyBinding, WindowBackgroundAppearance, WindowBounds, WindowKind,
    WindowOptions,
};
pub use root::*;

use crate::{entities::AppState, platform::cover_menu_bar};

pub fn run() -> io::Result<()> {
    Application::new().run(|cx: &mut App| {
        let bounds = cx
            .primary_display()
            .map(|display| display.bounds())
            .expect("No primary display!");

        cx.set_global(AppState {});

        cx.bind_keys([
            // Quit
            KeyBinding::new("escape", Dismiss, None),
            KeyBinding::new("q", Dismiss, None),
            // Navigations
            KeyBinding::new("left", Prev, None),
            KeyBinding::new("h", Prev, None),
            KeyBinding::new("right", Next, None),
            KeyBinding::new("l", Next, None),
            // Enter
            KeyBinding::new("enter", Enter, None),
        ]);

        cx.open_window(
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
                cover_menu_bar(window);

                cx.new(|cx| RootView::new(window, cx))
            },
        )
        .unwrap(); // allowed to crash!
    });

    Ok(())
}
