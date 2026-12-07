use std::{
    collections::BTreeSet,
    path::PathBuf,
    time::{Duration, Instant},
};

use gpui::{
    App, Context, Entity, FocusHandle, Focusable, IntoElement, ObjectFit, Render, Resource,
    RetainAllImageCache, Styled, Window, actions, div, ease_out_quint, hsla, img, prelude::*, px,
};

use crate::{
    platform::set_wallpaper,
    views::carousel::{Slot, evict},
    wallpaper::{
        model::Wallpaper,
        scanner::scan,
        thumbnail::{ThumbSize, ensure_thumbnail},
    },
};

actions!(picker, [Dismiss, Prev, Next, Enter]);

const GLIDE: Duration = Duration::from_millis(220);

pub struct RootView {
    focus_handle: FocusHandle,
    wallpapers: Vec<Wallpaper>,
    thumbs: Vec<Option<PathBuf>>,
    selected: usize,
    pos: f32,
    ///  NOTE:  (pos when the glide started, start time)
    glide: Option<(f32, Instant)>,
    loaded: BTreeSet<usize>,
    image_cache: Entity<RetainAllImageCache>,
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
                    view.pos = view.selected as f32;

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
            pos: 0.0,
            glide: None,
            loaded: BTreeSet::new(),
            image_cache: RetainAllImageCache::new(cx),
        }
    }

    fn prev(&mut self, _: &Prev, _window: &mut Window, cx: &mut Context<Self>) {
        if self.wallpapers.is_empty() || self.selected == 0 {
            return;
        }

        self.selected -= 1;

        assert!(self.selected < self.wallpapers.len());

        self.glide = Some((self.pos, Instant::now()));

        cx.notify();
    }

    fn next(&mut self, _: &Next, _window: &mut Window, cx: &mut Context<Self>) {
        if self.wallpapers.is_empty() || self.selected == self.wallpapers.len() - 1 {
            return;
        }

        self.selected += 1;

        assert!(self.selected < self.wallpapers.len());

        self.glide = Some((self.pos, Instant::now()));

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

        if let Some((from, start)) = self.glide {
            let t = (start.elapsed().as_secs_f32() / GLIDE.as_secs_f32()).min(1.0);
            let target = self.selected as f32;

            let ease = ease_out_quint();

            self.pos = from + (target - from) * ease(t);

            if t < 1. {
                window.request_animation_frame();
            } else {
                self.pos = target;
                self.glide = None;
            }
        }

        if !self.wallpapers.is_empty() {
            assert!(self.pos >= 0.0);
            assert!(self.pos <= (self.wallpapers.len() - 1) as f32);
        }

        let view_port = window.viewport_size();
        let vw = f32::from(view_port.width);
        let vh = f32::from(view_port.height);

        let mut slides = Vec::new();

        let len = self.wallpapers.len();

        if len > 0 {
            let max = Slot::MAX_OFFSET as f32;

            let lo = (self.pos - max).ceil().max(0.0) as usize;
            let hi = (self.pos + max).floor().min((len - 1) as f32) as usize;

            // NOTE: `saturating_sub` (avoid underflow). e.g. lo = 3, lo.saturating_sub(2) => 0
            let keep_lo = lo.saturating_sub(2);
            let keep_hi = (hi + 2).min(len - 1);

            let to_drop = evict(&self.loaded, keep_lo, keep_hi);

            for i in to_drop {
                if let Some(path) = &self.thumbs[i] {
                    let resource = Resource::Path(path.as_path().into());

                    self.image_cache
                        .update(cx, |cache, cx| cache.remove(&resource, window, cx))
                }
                self.loaded.remove(&i);
            }
            assert!(self.loaded.len() <= 2 * Slot::MAX_OFFSET as usize + 5);

            let mut indices: Vec<usize> = (lo..=hi).collect();

            indices.sort_by(|&a, &b| {
                let da = (a as f32 - self.pos).abs();
                let db = (b as f32 - self.pos).abs();

                db.total_cmp(&da)
            });

            for &i in &indices {
                let s = Slot::lerp(i as f32 - self.pos);

                let (w, h, left, top) = s.compute_size(vw, vh);

                match &self.thumbs[i] {
                    Some(path) => {
                        self.loaded.insert(i);

                        slides.push(
                            img(path.clone())
                                .image_cache(&self.image_cache)
                                .object_fit(ObjectFit::Cover)
                                .absolute()
                                .left(px(left))
                                .top(px(top))
                                .w(px(w))
                                .h(px(h))
                                .rounded(px(14. * s.scale))
                                .opacity(s.opacity)
                                .into_any_element(),
                        )
                    }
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
