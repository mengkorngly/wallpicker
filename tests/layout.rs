use std::{assert_matches, collections::BTreeSet};

use wallpicker::layout::{
    Layout, evict,
    slot::{Slot, WIDTH},
    visible_range,
};

#[test]
#[should_panic(expected = "outside")]
fn offset_out_of_range_panics() {
    Slot::new(3, Layout::Spread);
}

#[test]
fn offset_for_known_slot() {
    assert_eq!(
        Slot::new(-2, Layout::Spread),
        Slot {
            scale: 0.5,
            opacity: 0.0,
            dx: -1074.0
        }
    );
    assert_eq!(
        Slot::new(-1, Layout::Spread),
        Slot {
            scale: 0.7,
            opacity: 0.55,
            dx: -622.
        }
    );
    assert_eq!(
        Slot::new(0, Layout::Spread),
        Slot {
            scale: 1.0,
            opacity: 1.0,
            dx: 0.0
        }
    );
    assert_eq!(
        Slot::new(1, Layout::Spread),
        Slot {
            scale: 0.7,
            opacity: 0.55,
            dx: 622.
        }
    );
    assert_eq!(
        Slot::new(2, Layout::Spread),
        Slot {
            scale: 0.5,
            opacity: 0.0,
            dx: 1074.0
        }
    );
}

#[test]
fn lerp_equal_new() {
    for k in -2..=2 {
        assert_eq!(
            Slot::lerp(k as f32, Layout::Spread),
            Slot::new(k, Layout::Spread)
        );
    }
}

#[test]
fn lerp_scale() {
    let sl = Slot::lerp(0.5, Layout::Spread);

    assert_matches!(sl.scale, 0.7..1.0);
}

#[test]
#[should_panic(expected = "outside")]
fn lerp_should_panic() {
    let _sl = Slot::lerp(2.5, Layout::Spread);
}

#[test]
fn lerp_dx() {
    let sl = Slot::lerp(0.5, Layout::Spread);
    assert_matches!(sl.dx, 0.0..622.0);
    assert_eq!(sl.dx, 622.0 * 0.5); // NOTE: 622 x 0.5
}

#[test]
fn lerp_mirror() {
    assert_eq!(
        Slot::lerp(-0.5, Layout::Spread).dx,
        -Slot::lerp(0.5, Layout::Spread).dx
    );
}

#[test]
fn some_evict() {
    let loaded: BTreeSet<usize> = (96..=104).collect();
    assert_eq!(evict(&loaded, 97, 105), vec![96]);
}

#[test]
fn some_visible_ranges() {
    let pos = 31.999998_f32;
    let len = 100; // NOTE: number of wallpapers
    let (lo, hi) = visible_range(pos, len, Layout::Spread);

    assert!(lo <= hi);
    assert_eq!((lo, hi), (30, 33));

    for i in lo..=hi {
        assert!((i as f32 - pos).abs() <= 2.0);
    }
}

#[test]
#[should_panic(expected = "must be positive!")]
fn visible_range_pos_negative_panic() {
    let pos = -1.0_f32;
    let len = 3;
    visible_range(pos, len, Layout::Spread);
}

#[test]
#[should_panic(expected = "must be greater than zero")]
fn visible_range_zero_len_panic() {
    let pos = 31.999998_f32;
    let len = 0;
    visible_range(pos, len, Layout::Spread);
}

#[test]
#[should_panic(expected = "must be less than")]
fn visible_range_len_to_pos_panic() {
    let pos = 31.999998_f32;
    let len = 3;
    visible_range(pos, len, Layout::Spread);
}

#[test]
#[should_panic]
fn stack_offset_out_of_range_panic() {
    Slot::new(4, Layout::Stack);
}

#[test]
fn stack_right_edge_peek() {
    let right = |k| {
        let s = Slot::new(k, Layout::Stack);

        s.dx + WIDTH * s.scale / 2.
    };

    for k in 1..=3 {
        assert!((right(k) - right(k - 1) - 40.).abs() < 1e-3, "card {k}");
    }
}

#[test]
fn stack_is_fully_opaque() {
    for k in -3..=3 {
        assert_eq!(Slot::new(k, Layout::Stack).opacity, 1.0);
    }
}

#[test]
fn stack_mirrors() {
    assert_eq!(
        Slot::new(-2, Layout::Stack).dx,
        -Slot::new(2, Layout::Stack).dx
    );
}
