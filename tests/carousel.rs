use std::{assert_matches, collections::BTreeSet};

use wallpicker::views::carousel::{Slot, evict};

#[test]
#[should_panic(expected = "outside")]
fn offset_out_of_range_panics() {
    Slot::new(3);
}

#[test]
fn offset_for_known_slot() {
    assert_eq!(
        Slot::new(-2),
        Slot {
            scale: 0.5,
            opacity: 0.0,
            dx: -1074.0
        }
    );
    assert_eq!(
        Slot::new(-1),
        Slot {
            scale: 0.7,
            opacity: 0.55,
            dx: -622.
        }
    );
    assert_eq!(
        Slot::new(0),
        Slot {
            scale: 1.0,
            opacity: 1.0,
            dx: 0.0
        }
    );
    assert_eq!(
        Slot::new(1),
        Slot {
            scale: 0.7,
            opacity: 0.55,
            dx: 622.
        }
    );
    assert_eq!(
        Slot::new(2),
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
        assert_eq!(Slot::lerp(k as f32), Slot::new(k));
    }
}

#[test]
fn lerp_scale() {
    let sl = Slot::lerp(0.5);

    assert_matches!(sl.scale, 0.7..1.0);
}

#[test]
#[should_panic(expected = "outside")]
fn lerp_should_panic() {
    let _sl = Slot::lerp(2.5);
}

#[test]
fn lerp_dx() {
    let sl = Slot::lerp(0.5);
    assert_matches!(sl.dx, 0.0..622.);
    assert_eq!(sl.dx, 311.); // NOTE: 622 x 0.5
}

#[test]
fn lerp_mirror() {
    assert_eq!(Slot::lerp(-0.5).dx, -Slot::lerp(0.5).dx);
}

#[test]
fn some_evict() {
    let loaded: BTreeSet<usize> = (96..=104).collect();
    assert_eq!(evict(&loaded, 97, 105), vec![96]);
}
