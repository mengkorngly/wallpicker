pub mod carousel;
pub mod root;

use std::io;

use gpui::{
    App, AppContext, Application, KeyBinding, Window, WindowBackgroundAppearance, WindowBounds,
    WindowKind, WindowOptions,
};
pub use root::*;

use crate::entities::AppState;

pub fn run() -> io::Result<()> {
    Application::new().run(|cx: &mut App| {
        let bounds = cx
            .primary_display()
            .map(|display| display.bounds())
            .expect("No primary display!");

        cx.set_global(AppState {});

        cx.bind_keys([KeyBinding::new("escape", Dismiss, None)]);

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
            |window: &mut Window, cx: &mut App| cx.new(|cx| RootView::new(window, cx)),
        )
        .unwrap(); // allowed to crash!
    });

    Ok(())
}
