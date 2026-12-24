use std::{
    collections::{BTreeSet, HashSet},
    env::home_dir,
    path::PathBuf,
    time::{Duration, Instant},
};

use gpui::{
    Context, Entity, ObjectFit, Render, Resource, RetainAllImageCache, Styled, Window, div,
    ease_out_quint, hsla, img, prelude::*, px,
};

use crate::{
    layout::{Layout, evict, slot::Slot, visible_range},
    wallpaper::{
        model::Wallpaper,
        scanner::scan,
        thumbnail::{
            Thumb, ThumbSize, cache_key, ensure_thumbnail, nearest_pending, prune, thumb_name,
        },
    },
};

mod browse;
mod wallpaper;

pub struct Carousel {
    wallpapers: Vec<Wallpaper>,
    thumbs: Vec<Thumb>,
    selected: usize,
    pos: f32,
    glide: Option<(f32, Instant)>,
    loaded: BTreeSet<usize>,
    image_cache: Entity<RetainAllImageCache>,
    layout: Layout,
}

impl Carousel {
    pub const GLIDE: Duration = Duration::from_millis(220);

    pub fn new(dirs: Vec<PathBuf>, prune_cache: bool, cx: &mut Context<Self>) -> Self {
        let cache_dir = home_dir().unwrap().join("Library/Caches/wallpicker");

        cx.spawn(async move |this, cx| {
            let wallpapers = cx
                .background_executor()
                .spawn(async move { scan(&dirs) })
                .await;

            log::info!("Found {} wallpapers", wallpapers.len());

            if this
                .update(cx, |view, cx| {
                    view.thumbs = vec![Thumb::Pending; wallpapers.len()];
                    view.wallpapers = wallpapers.clone();
                    view.selected = wallpapers.len() / 2;
                    view.pos = view.selected as f32;

                    cx.notify();
                })
                .is_err()
            {
                return;
            }

            let cache = cache_dir.clone();
            let paths: Vec<PathBuf> = wallpapers.iter().map(|wp| wp.path.clone()).collect();

            cx.background_spawn(async move {
                if !prune_cache {
                    return;
                }

                // NOTE: A folder that can't be read right now (e.g. an unplugged drive) has its
                // thumbnails prune too!
                //
                // They're regenerated when it's back.
                let keep: HashSet<String> = paths
                    .iter()
                    .filter_map(|p| cache_key(p).ok())
                    .map(|key| thumb_name(&key, ThumbSize::Slide))
                    .collect();

                match prune(&cache, &keep) {
                    Ok(0) => {}
                    Ok(n) => log::info!("Pruned {n} stale thumbnails"),
                    Err(e) => log::warn!("Could not prune thumbnails: {e}"),
                }
            })
            .await;

            loop {
                // NOTE:
                // Err: the view was dropped (picker closed).
                // None: every thumbnail is done

                let Ok(Some((idx, wp))) = this.update(cx, |view, _| {
                    nearest_pending(&view.thumbs, view.selected)
                        .map(|i| (i, view.wallpapers[i].clone()))
                }) else {
                    return;
                };

                let cache = cache_dir.clone();
                let thumb = cx
                    .background_spawn(
                        async move { ensure_thumbnail(&wp, ThumbSize::Slide, &cache) },
                    )
                    .await;

                if this
                    .update(cx, |view, cx| {
                        view.thumbs[idx] = match thumb {
                            Ok(path) => Thumb::Ready(path),
                            Err(e) => {
                                log::warn!(
                                    "Thumbnail {}: {e}",
                                    view.wallpapers[idx].path.display()
                                );
                                Thumb::Failed
                            }
                        };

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
            layout: Layout::default(),
        }
    }

    pub fn set_layout(&mut self, layout: Layout, cx: &mut Context<Self>) {
        self.layout = layout;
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
            let max = self.layout.max_offset() as usize;

            let (lower, higher) = visible_range(self.pos, len, self.layout);

            let keep_lower = lower.saturating_sub(2);
            let keep_higher = (higher + 2).min(len - 1);

            let to_drop = evict(&self.loaded, keep_lower, keep_higher);

            for i in to_drop {
                if let Thumb::Ready(path) = &self.thumbs[i] {
                    let resource = Resource::Path(path.as_path().into());

                    self.image_cache
                        .update(cx, |cache, cx| cache.remove(&resource, window, cx))
                }
                self.loaded.remove(&i);
            }
            assert!(self.loaded.len() <= 2 * max + 5);

            let mut indices: Vec<usize> = (lower..=higher).collect();

            indices.sort_by(|&a, &b| {
                let da = (a as f32 - self.pos).abs();
                let db = (b as f32 - self.pos).abs();

                db.total_cmp(&da)
            });

            for &i in &indices {
                let s = Slot::lerp(i as f32 - self.pos, self.layout);

                let (w, h, left, top) = s.compute_size(vw, vh);

                match &self.thumbs[i] {
                    Thumb::Ready(path) if self.glide.is_none() || self.loaded.contains(&i) => {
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
                    _ => slides.push(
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
