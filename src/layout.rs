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
