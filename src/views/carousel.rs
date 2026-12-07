use std::collections::BTreeSet;

pub const WIDTH: f32 = 680.;
pub const HEIGHT: f32 = 425.;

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
