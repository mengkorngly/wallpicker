use gpui::{
    App, Context, FocusHandle, Focusable, IntoElement, Render, Styled, Window, actions, div, hsla,
    img, prelude::*, px,
};

actions!(picker, [Dismiss]);

pub struct RootView {
    focus_handle: FocusHandle,
}

impl RootView {
    pub fn new(window: &mut Window, cx: &mut Context<Self>) -> Self {
        let focus_handle = cx.focus_handle();
        focus_handle.focus(window);

        Self { focus_handle }
    }
}

impl Focusable for RootView {
    fn focus_handle(&self, _cx: &App) -> FocusHandle {
        self.focus_handle.clone()
    }
}

impl Render for RootView {
    fn render(&mut self, _window: &mut Window, _cx: &mut Context<Self>) -> impl IntoElement {
        div()
            // styling
            .bg(hsla(0.0, 0.0, 0.0, 0.5))
            .flex()
            .size_full()
            .justify_center()
            .items_center()
            // actions
            .track_focus(&self.focus_handle)
            .on_action(|_: &Dismiss, _window, cx| {
                cx.quit();
            })
            .child(
                img("~/Pictures/wallpapers/wallpaper.jpg")
                    .id("wp-id")
                    .w(px(680.))
                    .h(px(425.))
                    .rounded(px(14.)) // .bg(rgb(0x2196F3)),
                    .border(px(0.5))
                    .border_color(hsla(1.0, 1.0, 1.0, 1.5))
                    .with_loading(|| div().child("Loading...").into_any_element()),
            )
    }
}
