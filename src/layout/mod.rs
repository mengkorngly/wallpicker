use std::collections::BTreeSet;

pub mod slot;

pub use slot::{HEIGHT, Slot, WIDTH};

#[derive(Default, Debug, Clone, Copy, PartialEq, Eq)]
pub enum Layout {
    #[default]
    Spread,
    Stack,
}

impl Layout {
    const SPREAD_SCALES: [f32; 3] = [1.0, 0.7, 0.5];
    const STACK_SCALES: [f32; 4] = [1.0, 0.85, 0.74, 0.65];

    const SPREAD_OPACITIES: [f32; 3] = [1.0, 0.55, 0.0];

    const GAP: f32 = 44.; // Spread: space between cards
    const PEEK: f32 = 40.; // Stack: how far each card sticks out past the one in front

    fn scales(self) -> &'static [f32] {
        match self {
            Self::Spread => &Self::SPREAD_SCALES,
            Self::Stack => &Self::STACK_SCALES,
        }
    }

    pub fn max_offset(self) -> isize {
        self.scales().len() as isize - 1
    }

    fn opacity(self, n: usize) -> f32 {
        match self {
            Self::Spread => Self::SPREAD_OPACITIES[n],
            Self::Stack => 1.0,
        }
    }

    /// Distance from card `k-1`'s center to card `k`'s center
    fn step(self, k: usize) -> f32 {
        let scale = self.scales();

        match self {
            Self::Spread => WIDTH * scale[k - 1] / 2. + Self::GAP + WIDTH * scale[k] / 2.,
            Self::Stack => WIDTH * (scale[k - 1] - scale[k]) / 2. + Self::PEEK,
        }
    }
}

pub fn evict(loaded: &BTreeSet<usize>, keep_lo: usize, keep_hi: usize) -> Vec<usize> {
    loaded
        .iter()
        .copied()
        .filter(|&i| i < keep_lo || i > keep_hi)
        .collect()
}

pub fn visible_range(pos: f32, len: usize, layout: Layout) -> (usize, usize) {
    assert!(len > 0, "len {len} must be greater than zero");
    assert!(pos >= 0.0, "pos {pos} must be positive!");
    assert!(
        pos <= (len - 1) as f32,
        "pos: ({pos}) must be less than or equal to ({last_idx})",
        last_idx = len - 1
    );

    let max = layout.max_offset() as usize;

    // NOTE: `saturating_sub` (avoid underflow). e.g. lo = 3, lo.saturating_sub(9) => 0 instead of -6
    let lower = (pos.ceil() as usize).saturating_sub(max);
    let higher = (pos.floor() as usize + max).min(len - 1);

    // NOTE: I promise that the `lower` will never be greater than `higher`
    assert!(lower <= higher);

    (lower, higher)
}
