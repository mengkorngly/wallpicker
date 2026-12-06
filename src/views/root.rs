use std::path::PathBuf;

use gpui::{
    App, Context, FocusHandle, Focusable, IntoElement, ObjectFit, Render, Styled, Window, actions,
    div, hsla, img, prelude::*, px,
};

use crate::{
    platform::set_wallpaper,
    views::carousel::Slot,
    wallpaper::{
        model::Wallpaper,
        scanner::scan,
        thumbnail::{ThumbSize, ensure_thumbnail},
    },
};

actions!(picker, [Dismiss, Prev, Next, Enter]);

pub struct RootView {
    focus_handle: FocusHandle,
    wallpapers: Vec<Wallpaper>,
    thumbs: Vec<Option<PathBuf>>,
    selected: usize,
    offsets: Vec<isize>,
}

impl RootView {
    pub fn new(window: &mut Window, cx: &mut Context<Self>) -> Self {
        let focus_handle = cx.focus_handle();
        focus_handle.focus(window);

        let dirs = [
            PathBuf::from("/Users/mengkorngly/Pictures/wallpapers/vyrx-dev/gruvbox"),
            PathBuf::from("/Users/mengkorngly/Pictures/wallpapers/vyrx-dev/others"),
        ];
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
                            Err(e) => eprintln!("Thumbnail {}: {e}", src.display()),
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
            offsets: Slot::draw_offset_order(),
        }
    }

    fn prev(&mut self, _: &Prev, _window: &mut Window, cx: &mut Context<Self>) {
        if self.wallpapers.is_empty() || self.selected == 0 {
            return;
        }

        self.selected -= 1;

        assert!(self.selected < self.wallpapers.len());

        cx.notify();
    }

    fn next(&mut self, _: &Next, _window: &mut Window, cx: &mut Context<Self>) {
        if self.wallpapers.is_empty() || self.selected == self.wallpapers.len() - 1 {
            return;
        }

        self.selected += 1;

        assert!(self.selected < self.wallpapers.len());

        cx.notify();
    }

    fn enter(&mut self, _: &Enter, _window: &mut Window, cx: &mut Context<Self>) {
        if self.wallpapers.is_empty() {
            return;
        }

        assert!(self.selected < self.wallpapers.len());

        let path = self.wallpapers[self.selected].path.clone();

        cx.spawn(async move |_this, cx| {
            if let Err(e) = cx
                .background_executor()
                .spawn(async move { set_wallpaper(&path) })
                .await
            {
                eprintln!("Could not set wallpaper: {e}");
            }

            cx.update(|cx| cx.quit()).ok();
        })
        .detach();
    }

    fn dismiss(&mut self, _: &Dismiss, _window: &mut Window, cx: &mut Context<Self>) {
        cx.quit();
    }
}

impl Render for RootView {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        assert_eq!(self.thumbs.len(), self.wallpapers.len());

        let view_port = window.viewport_size();
        let vw = f32::from(view_port.width);
        let vh = f32::from(view_port.height);

        let mut slides = Vec::new();

        for &offset in &self.offsets {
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
            .relative()
            .size_full()
            .bg(hsla(0.0, 0.0, 0.0, 0.35))
            // events
            .track_focus(&self.focus_handle)
            .on_action(cx.listener(Self::dismiss))
            .on_action(cx.listener(Self::prev))
            .on_action(cx.listener(Self::next))
            .on_action(cx.listener(Self::enter))
            .children(slides)
    }
}

impl Focusable for RootView {
    fn focus_handle(&self, _cx: &App) -> FocusHandle {
        self.focus_handle.clone()
    }
}
