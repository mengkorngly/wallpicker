use gpui::{
    App, Context, Entity, FocusHandle, Focusable, IntoElement, Render, Styled, Window, div, hsla,
    prelude::*, px,
};

mod search;

use crate::{
    app::{apply_wallpaper, close_picker},
    entities::AppState,
    layout::HEIGHT,
    views::{action::*, carousel::Carousel},
};

pub struct RootView {
    focus_handle: FocusHandle,
    carousel: Entity<Carousel>,
    query: Option<String>,
    last_match: Option<usize>,
}

impl RootView {
    pub fn new(window: &mut Window, cx: &mut Context<Self>) -> Self {
        let focus_handle = cx.focus_handle();
        focus_handle.focus(window, cx);

        let state = cx.global::<AppState>();
        let dirs = state.config.folders.clone();
        // The default folders aren't the user's, so their thumbnails must stay.
        let prune_cache = !state.is_fallback;
        let carousel = cx.new(|cx| Carousel::new(dirs, prune_cache, cx));

        Self {
            focus_handle,
            carousel,
            query: None,
            last_match: None,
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

        apply_wallpaper(cx, &path);
    }
}

impl Render for RootView {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let vh = f32::from(window.viewport_size().height);

        let pill = self.query.as_ref().map(|query| {
            let matched = match self.last_match {
                Some(idx) => self.carousel.read(cx).wallpapers()[idx].name.clone(),
                None if query.trim().is_empty() => String::new(),
                None => "No match".into(),
            };

            div()
                .absolute()
                .top(px(vh / 2. + HEIGHT / 2. + 32.))
                .left_0()
                .right_0()
                .flex()
                .justify_center()
                .child(
                    div()
                        .flex()
                        .gap_3()
                        .px_4()
                        .py_3()
                        .rounded_full()
                        .bg(hsla(0., 0., 0., 0.6))
                        .text_size(px(16.))
                        .child(
                            div()
                                .text_color(hsla(0., 0., 1., 1.))
                                .child(format!("{query} |")),
                        )
                        .child(div().text_color(hsla(0., 0., 1., 0.5)).child(matched)),
                )
        });

        div()
            // styling
            .relative()
            .size_full()
            .bg(hsla(0.0, 0.0, 0.0, 0.35))
            // events
            .track_focus(&self.focus_handle)
            .key_context(if self.query.is_some() { "Search" } else { "Picker" })
            .on_key_down(cx.listener(Self::type_key))
            .on_action(cx.listener(Self::prev))
            .on_action(cx.listener(Self::next))
            .on_action(cx.listener(Self::enter))
            .on_action(cx.listener(Self::start_search))
            .on_action(cx.listener(Self::exit_search))
            .on_action(cx.listener(|_, _: &Dismiss, window, cx| {
                close_picker(window, cx);
            }))
            .child(self.carousel.clone())
            .children(pill)
    }
}

impl Focusable for RootView {
    fn focus_handle(&self, _cx: &App) -> FocusHandle {
        self.focus_handle.clone()
    }
}
