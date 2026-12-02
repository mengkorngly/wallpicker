use std::path::PathBuf;

use gpui::{
    App, Context, FocusHandle, Focusable, IntoElement, ObjectFit, Render, Styled, Window, actions,
    div, hsla, img, prelude::*, px,
};

use crate::{
    views::carousel::Slot,
    wallpaper::{
        model::Wallpaper,
        scanner::scan,
        thumbnail::{ThumbSize, ensure_thumbnail},
    },
};

actions!(picker, [Dismiss]);

pub struct RootView {
    focus_handle: FocusHandle,
    wallpapers: Vec<Wallpaper>,
    thumbs: Vec<Option<PathBuf>>,
    selected: usize,
}

impl RootView {
    pub fn new(window: &mut Window, cx: &mut Context<Self>) -> Self {
        let focus_handle = cx.focus_handle();
        focus_handle.focus(window);

        let dirs = [PathBuf::from("/Users/mengkorngly/Pictures/wallpapers")];
        let cache_dir = std::env::home_dir()
            .unwrap()
            .join("Library/Caches/wallpicker");

        cx.spawn(async move |this, cx| {
            let wallpapers = cx
                .background_executor()
                .spawn(async move { scan(&dirs) })
                .await;

            if this
                .update(cx, |view, cx| {
                    view.thumbs = vec![None; wallpapers.len()];
                    view.wallpapers = wallpapers.clone();
                    view.selected = wallpapers.len() / 2;

                    cx.notify();
                })
                .is_err()
            {
                return;
            }

            for (i, wp) in wallpapers.into_iter().enumerate() {
                let cache = cache_dir.clone();
                let src = wp.path.clone();

                let thumb = cx
                    .background_executor()
                    .spawn(async move { ensure_thumbnail(&wp, ThumbSize::Slide, &cache) })
                    .await;

                if this
                    .update(cx, |view, cx| {
                        match thumb {
                            Ok(path) => view.thumbs[i] = Some(path),
                            Err(e) => {
                                eprintln!("Thumbnail {}: {e}", src.display())
                            }
                        }
                        cx.notify();
                    })
                    .is_err()
                {
                    return;
                }
            }
        })
        .detach();

        Self {
            focus_handle,
            wallpapers: vec![],
            thumbs: vec![],
            selected: 0,
        }
    }
}

impl Focusable for RootView {
    fn focus_handle(&self, _cx: &App) -> FocusHandle {
        self.focus_handle.clone()
    }
}

impl Render for RootView {
    fn render(&mut self, window: &mut Window, _cx: &mut Context<Self>) -> impl IntoElement {
        let view_port = window.viewport_size();
        let vw = f32::from(view_port.width);
        let vh = f32::from(view_port.height);

        let mut slides = Vec::new();

        let mut offsets: Vec<isize> = (-Slot::MAX_OFFSET..=Slot::MAX_OFFSET).collect();
        offsets.sort_by_key(|o| std::cmp::Reverse(o.abs()));

        for offset in offsets {
            let index = self.selected as isize + offset;

            if index < 0 || index >= self.wallpapers.len() as isize {
                continue;
            }

            let s = Slot::new(offset);

            let (w, h, left, top) = s.compute_size(vw, vh);

            match &self.thumbs[index as usize] {
                Some(path) => slides.push(
                    img(path.clone())
                        .object_fit(ObjectFit::Cover)
                        .absolute()
                        .left(px(left))
                        .top(px(top))
                        .w(px(w))
                        .h(px(h))
                        .rounded(px(14. * s.scale))
                        .opacity(s.opacity)
                        .into_any_element(),
                ),
                None => slides.push(
                    div()
                        .bg(hsla(0., 0., 1., 0.06))
                        .absolute()
                        .left(px(left))
                        .top(px(top))
                        .w(px(w))
                        .h(px(h))
                        .rounded(px(14. * s.scale))
                        .opacity(s.opacity)
                        .into_any_element(),
                ),
            }
        }

        div()
            // styling
            .bg(hsla(0.0, 0.0, 0.0, 0.5))
            .size_full()
            .relative()
            // events
            .track_focus(&self.focus_handle)
            .on_action(|_: &Dismiss, _window, cx| {
                cx.quit();
            })
            .children(slides)
    }
}
