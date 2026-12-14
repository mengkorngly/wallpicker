use crate::layout::Layout;

pub const WIDTH: f32 = 680.;
pub const HEIGHT: f32 = 425.;

#[derive(Debug, Copy, Clone, PartialEq)]
pub struct Slot {
    pub scale: f32,
    pub opacity: f32,
    pub dx: f32,
}

impl Slot {
    pub fn new(offset: isize, layout: Layout) -> Self {
        let max = layout.max_offset();

        assert!(offset.abs() <= max, "offset {offset} outside ±{max}");

        let n = offset.unsigned_abs();

        // walk outwards from the center, adding half-widths and gaps
        let dx: f32 = (1..=n).map(|k| layout.step(k)).sum();

        Self {
            scale: layout.scales()[n],
            opacity: layout.opacity(n),
            dx: dx * offset.signum() as f32,
        }
    }

    pub fn lerp(offset: f32, layout: Layout) -> Self {
        let max = layout.max_offset() as f32;

        assert!(offset.abs() <= max, "offset {offset} outside ±{max}");

        let a = offset.floor();
        let b = offset.ceil();

        let sa = Self::new(a as isize, layout);
        let sb = Self::new(b as isize, layout);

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
