use super::field::{
    EntryKind, FocusedField, KeepTarget, Pointer, entry_kind, focused_field, ime_cover_px,
    is_tap_control, should_click,
};

const NONE: FocusedField = FocusedField::None;
const KIT_FIELD: FocusedField = FocusedField::KitField;
const SHEET: FocusedField = FocusedField::SheetField;

#[test]
fn desktop_has_no_ime_cover() {
    for field in [NONE, KIT_FIELD, SHEET] {
        assert_eq!(ime_cover_px(Pointer::Fine, field, 400.0, 800.0), 0.0);
        assert_eq!(ime_cover_px(Pointer::Fine, field, 0.0, 800.0), 0.0);
    }
}

#[test]
fn fallback_only_while_focused_and_unmeasured() {
    for field in [KIT_FIELD, SHEET] {
        assert_eq!(ime_cover_px(Pointer::Coarse, field, 0.0, 800.0), 360.0);
        assert_eq!(ime_cover_px(Pointer::Coarse, field, 50.0, 800.0), 360.0);
        // At least 240 px on a short layout.
        assert_eq!(ime_cover_px(Pointer::Coarse, field, 0.0, 400.0), 240.0);
    }
    assert_eq!(ime_cover_px(Pointer::Coarse, NONE, 0.0, 800.0), 0.0);
}

#[test]
fn blur_keeps_measured_coverage() {
    for field in [NONE, KIT_FIELD, SHEET] {
        assert_eq!(ime_cover_px(Pointer::Coarse, field, 300.0, 800.0), 300.0);
    }
}

#[test]
fn entry_kind_table() {
    let cases: [(&str, Option<&str>, bool, bool, EntryKind); 17] = [
        ("input", None, false, false, EntryKind::Text),
        ("input", Some("text"), false, false, EntryKind::Text),
        ("input", Some("search"), false, false, EntryKind::Text),
        ("input", Some("NUMBER"), false, false, EntryKind::Text),
        ("input", Some("made-up"), false, false, EntryKind::Text),
        ("input", Some("text"), true, false, EntryKind::NotEntry),
        ("textarea", None, false, false, EntryKind::Text),
        ("textarea", None, true, false, EntryKind::NotEntry),
        ("div", None, false, true, EntryKind::Text),
        ("select", None, false, false, EntryKind::NativePicker),
        ("input", Some("date"), false, false, EntryKind::NativePicker),
        ("input", Some("time"), false, false, EntryKind::NativePicker),
        ("input", Some("checkbox"), false, false, EntryKind::Toggle),
        ("input", Some("radio"), false, false, EntryKind::Toggle),
        ("input", Some("submit"), false, false, EntryKind::NotEntry),
        ("input", Some("range"), false, false, EntryKind::NotEntry),
        ("button", None, false, false, EntryKind::NotEntry),
    ];
    for (tag, kind, read_only, editable, want) in cases {
        assert_eq!(
            entry_kind(tag, kind, read_only, editable),
            want,
            "{tag} {kind:?}"
        );
    }
}

#[test]
fn focused_field_scope() {
    // .kit-field keeps its behaviour wherever it is.
    for entry in [
        EntryKind::Text,
        EntryKind::NativePicker,
        EntryKind::NotEntry,
    ] {
        assert_eq!(focused_field(true, entry, false), KIT_FIELD);
        assert_eq!(focused_field(true, entry, true), KIT_FIELD);
    }
    assert_eq!(focused_field(false, EntryKind::Text, true), SHEET);
    assert_eq!(focused_field(false, EntryKind::Text, false), NONE);
    for entry in [
        EntryKind::NativePicker,
        EntryKind::Toggle,
        EntryKind::NotEntry,
    ] {
        assert_eq!(focused_field(false, entry, true), NONE);
    }
    assert!(KIT_FIELD.needs_room() && SHEET.needs_room() && !NONE.needs_room());
}

#[test]
fn sheet_tap_controls_keep_the_keyboard() {
    assert!(is_tap_control("button", None, None, false));
    assert!(is_tap_control("div", None, Some("button"), false));
    assert!(is_tap_control("a", None, None, true));
    assert!(!is_tap_control("a", None, None, false));
    assert!(is_tap_control("input", Some("checkbox"), None, false));
    assert!(is_tap_control("input", Some("Radio"), None, false));
    assert!(!is_tap_control("input", Some("text"), None, false));
    assert!(!is_tap_control("input", None, None, false));
    assert!(!is_tap_control("input", Some("date"), None, false));
    assert!(!is_tap_control("textarea", None, None, false));
    assert!(!is_tap_control("select", None, None, false));
}

#[test]
fn sheet_control_clicks_only_under_8px() {
    assert!(should_click(KeepTarget::SheetControl, 0.0));
    assert!(should_click(KeepTarget::SheetControl, 7.9));
    assert!(!should_click(KeepTarget::SheetControl, 8.0));
    // .kit-keep-keyboard buttons are unchanged.
    assert!(should_click(KeepTarget::KeepKeyboardButton, 40.0));
}
