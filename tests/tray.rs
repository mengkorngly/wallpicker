use wallpicker::tray::{MENU_TEXT_MAX, menu_text};

#[test]
fn short_text_stays() {
    let text = "é".repeat(MENU_TEXT_MAX);

    assert_eq!(menu_text(&text), text);
}

#[test]
fn long_text_is_cut() {
    let text = menu_text(&"é".repeat(MENU_TEXT_MAX + 1));

    assert_eq!(text.chars().count(), MENU_TEXT_MAX);
    assert!(text.ends_with('…'));
}

#[test]
fn ampersand_is_kept() {
    assert_eq!(menu_text("you & me!"), "you && me!");
}
