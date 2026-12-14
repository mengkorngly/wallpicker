use std::{
    collections::BTreeSet,
    env::home_dir,
    path::PathBuf,
    time::{Duration, Instant},
};

use gpui::{
    Context, Entity, ObjectFit, Render, Resource, RetainAllImageCache, Styled, Window, div,
    ease_out_quint, hsla, img, prelude::*, px,
};

use crate::wallpaper::{
    model::Wallpaper,
    scanner::scan,
    thumbnail::{ThumbSize, ensure_thumbnail},
};

pub const WIDTH: f32 = 680.;
pub const HEIGHT: f32 = 425.;

pub struct Carousel {
    wallpapers: Vec<Wallpaper>,
    thumbs: Vec<Option<PathBuf>>,
    selected: usize,
    pos: f32,
    glide: Option<(f32, Instant)>,
    loaded: BTreeSet<usize>,
    image_cache: Entity<RetainAllImageCache>,
}

impl Carousel {
    pub const GLIDE: Duration = Duration::from_millis(220);
    pub fn new(dirs: Vec<PathBuf>, cx: &mut Context<Self>) -> Self {
        let cache_dir = home_dir().unwrap().join("Library/Caches/wallpicker");

        cx.spawn(async move |this, cx| {
            let wallpapers = cx
                .background_executor()
                .spawn(async move { scan(&dirs) })
                .await;

            log::info!("Found {} wallpapers", wallpapers.len());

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
                            Err(e) => log::warn!("Thumbnail {}: {e}", src.display()),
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
            wallpapers: vec![],
            thumbs: vec![],
            selected: 0,
            pos: 0.0,
            glide: None,
            loaded: BTreeSet::new(),
            image_cache: RetainAllImageCache::new(cx),
        }
    }

    pub fn wallpapers(&self) -> &[Wallpaper] {
        &self.wallpapers
    }

    pub fn selected_wallpaper(&self) -> Option<&Wallpaper> {
        self.wallpapers.get(self.selected)
    }

    pub fn prev(&mut self, cx: &mut Context<Self>) {
        if self.wallpapers.is_empty() || self.selected == 0 {
            return;
        }

        self.selected -= 1;

        self.notify_navigate(cx);
    }

    pub fn next(&mut self, cx: &mut Context<Self>) {
        if self.wallpapers.is_empty() || self.selected == self.wallpapers.len() - 1 {
            return;
        }

        self.selected += 1;

        self.notify_navigate(cx);
    }

    pub fn select(&mut self, idx: usize, cx: &mut Context<Self>) {
        assert!(
            idx < self.wallpapers.len(),
            "Select {idx} of {}",
            self.wallpapers.len()
        );

        if idx != self.selected {
            self.selected = idx;
            self.notify_navigate(cx);
        }
    }

    fn notify_navigate(&mut self, cx: &mut Context<Self>) {
        assert!(self.selected < self.wallpapers.len());

        self.glide = Some((self.pos, Instant::now()));

        cx.notify();
    }
}

impl Render for Carousel {
    fn render(
        &mut self,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> impl gpui::prelude::IntoElement {
        assert_eq!(self.thumbs.len(), self.wallpapers.len());

        if let Some((from, start)) = self.glide {
            let t = (start.elapsed().as_secs_f32() / Self::GLIDE.as_secs_f32()).min(1.0);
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
            const MAX: usize = Slot::MAX_OFFSET as usize;

            let (lower, higher) = visible_range(self.pos, len);

            let keep_lower = lower.saturating_sub(2);
            let keep_higher = (higher + 2).min(len - 1);

            let to_drop = evict(&self.loaded, keep_lower, keep_higher);

            for i in to_drop {
                if let Some(path) = &self.thumbs[i] {
                    let resource = Resource::Path(path.as_path().into());

                    self.image_cache
                        .update(cx, |cache, cx| cache.remove(&resource, window, cx))
                }
                self.loaded.remove(&i);
            }
            assert!(self.loaded.len() <= 2 * MAX + 5);

            let mut indices: Vec<usize> = (lower..=higher).collect();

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

        div().relative().size_full().children(slides)
    }
}

#[derive(Debug, Copy, Clone, PartialEq)]
pub struct Slot {
    pub scale: f32,
    pub opacity: f32,
    pub dx: f32,
}

impl Slot {
    const SCALES: [f32; 3] = [1.0, 0.7, 0.5];
    const OPACITIES: [f32; 3] = [1.0, 0.55, 0.0];
    const GAP: f32 = 44.;

    pub const MAX_OFFSET: isize = (Self::SCALES.len() - 1) as isize;

    pub fn new(offset: isize) -> Self {
        assert!(
            offset.abs() <= Self::MAX_OFFSET,
            "offset {offset} outside ±{}",
            Self::MAX_OFFSET
        );

        let n = offset.unsigned_abs();

        // walk outwards from the center, adding half-widths and gaps
        let mut dx = 0.;
        for k in 1..=n {
            dx += WIDTH * Self::SCALES[k - 1] / 2. + Self::GAP + WIDTH * Self::SCALES[k] / 2.;
        }

        Self {
            scale: Self::SCALES[n],
            opacity: Self::OPACITIES[n],
            dx: dx * offset.signum() as f32,
        }
    }

    pub fn lerp(offset: f32) -> Self {
        assert!(
            offset.abs() <= Self::MAX_OFFSET as f32,
            "offset {offset} outside ±{}",
            Self::MAX_OFFSET
        );

        let a = offset.floor();
        let b = offset.ceil();

        let sa = Self::new(a as isize);
        let sb = Self::new(b as isize);

        let t = offset - a;

        let scale = sa.scale + (sb.scale - sa.scale) * t;
        let opacity = sa.opacity + (sb.opacity - sa.opacity) * t;
        let dx = sa.dx + (sb.dx - sa.dx) * t;

        Self { scale, opacity, dx }
    }

    pub fn compute_size(self, vw: f32, vh: f32) -> (f32, f32, f32, f32) {
        let w = WIDTH * self.scale;
        let h = HEIGHT * self.scale;

        let left = vw / 2.0 + self.dx - w / 2.0;
        let top = vh / 2.0 - h / 2.0;

        (w, h, left, top)
    }
}

pub fn evict(loaded: &BTreeSet<usize>, keep_lo: usize, keep_hi: usize) -> Vec<usize> {
    loaded
        .iter()
        .copied()
        .filter(|&i| i < keep_lo || i > keep_hi)
        .collect()
}

pub fn visible_range(pos: f32, len: usize) -> (usize, usize) {
    assert!(len > 0, "len {len} must be greater than zero");
    assert!(pos >= 0.0, "pos {pos} must be positive!");
    assert!(
        pos <= (len - 1) as f32,
        "pos: ({pos}) must be less than or equal to ({last_idx})",
        last_idx = len - 1
    );

    // NOTE: `saturating_sub` (avoid underflow). e.g. lo = 3, lo.saturating_sub(9) => 0 instead of -6
    let lower = (pos.ceil() as usize).saturating_sub(Slot::MAX_OFFSET as usize);
    let higher = (pos.floor() as usize + Slot::MAX_OFFSET as usize).min(len - 1);

    // NOTE: I promise that the `lower` will never be greater than `higher`
    assert!(lower <= higher);

    (lower, higher)
}
