use gpui::{Context, KeyDownEvent, Window};

use crate::{
    layout::Layout,
    views::action::{ExitSearch, StartSearch},
    wallpaper::search::best_match,
};

use super::RootView;

impl RootView {
    pub(super) fn start_search(&mut self, _: &StartSearch, _: &mut Window, cx: &mut Context<Self>) {
        self.query = Some(String::new());
        self.last_match = None;
        self.carousel
            .update(cx, |carousel, cx| carousel.set_layout(Layout::Stack, cx));

        cx.notify();
    }

    pub(super) fn exit_search(&mut self, _: &ExitSearch, _: &mut Window, cx: &mut Context<Self>) {
        self.query = None;
        self.last_match = None;
        self.carousel
            .update(cx, |carousel, cx| carousel.set_layout(Layout::Spread, cx));

        cx.notify();
    }

    pub(super) fn type_key(
        &mut self,
        event: &KeyDownEvent,
        _: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let Some(query) = self.query.as_mut() else {
            return;
        };

        let ks = &event.keystroke;

        if ks.modifiers.platform || ks.modifiers.control {
            return;
        }

        if ks.key == "backspace" {
            query.pop();
        } else if let Some(text) = ks
            .key_char
            .as_ref()
            .filter(|t| !t.chars().any(char::is_control))
        {
            query.push_str(text);
        } else {
            return;
        }

        let query = query.clone(); // end the borrow of `self.query` before using `self`
        cx.stop_propagation();
        self.jump_to(&query, cx);
    }

    fn jump_to(&mut self, query: &str, cx: &mut Context<Self>) {
        let found = best_match(self.carousel.read(cx).wallpapers(), query);
        self.last_match = found;

        if let Some(idx) = found {
            self.carousel
                .update(cx, |carousel, cx| carousel.select(idx, cx));
        }

        cx.notify();
    }
}
