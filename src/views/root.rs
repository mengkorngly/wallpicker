use gpui::{
    App, Context, FocusHandle, Focusable, IntoElement, Render, Styled, Window, actions, div, hsla,
    prelude::*, px, rgb,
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
                div()
                    .w(px(680.))
                    .h(px(425.))
                    .rounded(px(14.))
                    .bg(rgb(0x2196F3)),
            )
    }
}
