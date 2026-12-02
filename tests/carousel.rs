use wallpicker::views::carousel::Slot;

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
