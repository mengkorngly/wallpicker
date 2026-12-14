use gpui::{
    App, Context, Entity, FocusHandle, Focusable, IntoElement, Render, Styled, Window, div, hsla,
    prelude::*,
};

use crate::{
    app::close_picker,
    entities::AppState,
    platform::set_wallpaper,
    views::{action::*, carousel::Carousel},
};

pub struct RootView {
    focus_handle: FocusHandle,
    carousel: Entity<Carousel>,
}

impl RootView {
    pub fn new(window: &mut Window, cx: &mut Context<Self>) -> Self {
        let focus_handle = cx.focus_handle();
        focus_handle.focus(window);

        let dirs = cx.global::<AppState>().config.folders.clone();
        let carousel = cx.new(|cx| Carousel::new(dirs, cx));

        Self {
            focus_handle,
            carousel,
        }
    }

    fn prev(&mut self, _: &Prev, _: &mut Window, cx: &mut Context<Self>) {
        self.carousel.update(cx, |carousel, cx| carousel.prev(cx));
    }

    fn next(&mut self, _: &Next, _: &mut Window, cx: &mut Context<Self>) {
        self.carousel.update(cx, |carousel, cx| carousel.next(cx));
    }

    fn enter(&mut self, _: &Enter, window: &mut Window, cx: &mut Context<Self>) {
        let Some(path) = self
            .carousel
            .read(cx)
            .selected_wallpaper()
            .map(|wp| wp.path.clone())
        else {
            return;
        };

        close_picker(window, cx);

        match set_wallpaper(&path) {
            Ok(()) => log::info!("New wallpaper set: {}", path.display()),
            Err(e) => log::error!("Could not set wallpaper: {e}"),
        }
    }
}

impl Render for RootView {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        div()
            // styling
            .relative()
            .size_full()
            .bg(hsla(0.0, 0.0, 0.0, 0.35))
            // events
            .track_focus(&self.focus_handle)
            .on_action(cx.listener(Self::prev))
            .on_action(cx.listener(Self::next))
            .on_action(cx.listener(Self::enter))
            .on_action(cx.listener(|_, _: &Dismiss, window, cx| {
                close_picker(window, cx);
            }))
            .child(self.carousel.clone())
    }
}

impl Focusable for RootView {
    fn focus_handle(&self, _cx: &App) -> FocusHandle {
        self.focus_handle.clone()
    }
}
