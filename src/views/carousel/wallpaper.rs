use gpui::Context;

use crate::wallpaper::model::Wallpaper;

use super::Carousel;

impl Carousel {
    pub(crate) fn wallpapers(&self) -> &[Wallpaper] {
        &self.wallpapers
    }

    pub(crate) fn selected_wallpaper(&self) -> Option<&Wallpaper> {
        self.wallpapers.get(self.selected)
    }

    pub(crate) fn select(&mut self, idx: usize, cx: &mut Context<Self>) {
        assert!(
            idx < self.wallpapers.len(),
            "Select {idx} of {}",
            self.wallpapers.len()
        );

        if idx != self.selected {
            self.selected = idx;

            let near = self.layout.max_offset() as f32 + 1.;
            let distance = idx as f32 - self.pos;
            if distance.abs() > near {
                self.pos = idx as f32 - near * distance.signum();
            }

            self.notify_navigate(cx);
        }
    }
}
