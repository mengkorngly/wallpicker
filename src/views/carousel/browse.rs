use std::time::Instant;

use gpui::Context;

use super::Carousel;

impl Carousel {
    pub(crate) fn prev(&mut self, cx: &mut Context<Self>) {
        if self.wallpapers.is_empty() || self.selected == 0 {
            return;
        }

        self.selected -= 1;

        self.notify_navigate(cx);
    }

    pub(crate) fn next(&mut self, cx: &mut Context<Self>) {
        if self.wallpapers.is_empty() || self.selected == self.wallpapers.len() - 1 {
            return;
        }

        self.selected += 1;

        self.notify_navigate(cx);
    }

    pub(super) fn notify_navigate(&mut self, cx: &mut Context<Self>) {
        assert!(self.selected < self.wallpapers.len());

        self.glide = Some((self.pos, Instant::now()));

        cx.notify();
    }
}
