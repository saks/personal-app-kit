const SHEET_CSS: &str = include_str!("../../../css/sheet.css");

/// The declaration block of the first rule whose selector list is exactly `selector`.
fn css_rule(selector: &str) -> &'static str {
    let open = format!("\n{selector} {{\n");
    let start = SHEET_CSS
        .find(&open)
        .unwrap_or_else(|| panic!("no rule {selector}"))
        + open.len();
    let end = start + SHEET_CSS[start..].find('}').unwrap();
    &SHEET_CSS[start..end]
}

#[test]
fn backdrop_reads_the_documented_scrim_property_defaulting_to_daisyui() {
    let rule = css_rule(".kit-sheet > .modal-backdrop");
    assert!(
        rule.contains("background: var(--kit-sheet-backdrop, oklch(0% 0 0 / 0.4));"),
        "{rule}"
    );
    assert!(
        rule.contains("position: fixed;") && rule.contains("inset: 0;"),
        "{rule}"
    );
    // The kit only reads the property, so a value on :root/html or on
    // .kit-sheet both reach the backdrop.
    assert!(!SHEET_CSS.contains("--kit-sheet-backdrop:"));
}

#[test]
fn modal_itself_is_transparent_and_the_scrim_keyframes_are_gone() {
    let rule = css_rule(".kit-sheet");
    assert!(rule.contains("background-color: transparent;"), "{rule}");
    assert!(
        !SHEET_CSS.contains("kit-sheet-scrim"),
        "scrim keyframes remain"
    );
}

#[test]
fn backdrop_fade_stays_instant_under_reduced_motion() {
    let reduced = &SHEET_CSS[SHEET_CSS
        .find("@media (prefers-reduced-motion: reduce)")
        .unwrap()..];
    let block = &reduced[..reduced.find("animation: none;").unwrap()];
    assert!(block.contains(".kit-sheet > .modal-backdrop,"), "{block}");
    assert!(
        block.contains(".kit-sheet[data-kit-sheet-exit] > .modal-backdrop,"),
        "{block}"
    );
}

#[test]
fn footer_inset_is_scoped_to_bottom_sheets() {
    assert!(SHEET_CSS.contains("\n.modal-bottom.kit-sheet .kit-sheet-foot {\n"));
    assert!(!SHEET_CSS.contains("\n.kit-sheet-foot {\n"));
}

#[test]
fn swipe_handle_and_head_have_the_documented_geometry() {
    let handle = css_rule(".kit-sheet-handle");
    for decl in [
        "height: 20px;",
        "width: 100%;",
        "user-select: none;",
        "touch-action: none;",
    ] {
        assert!(handle.contains(decl), "{decl} missing in {handle}");
    }
    assert!(css_rule(".kit-sheet-handle::after").contains("inset: 0 0 -12px;"));
    let pill = css_rule(".kit-sheet-handle-pill");
    assert!(
        pill.contains("width: 48px;")
            && pill.contains("height: 4px;")
            && pill.contains("border-radius: 9999px;"),
        "{pill}"
    );
    let head = css_rule(".kit-sheet-head");
    assert!(head.contains("touch-action: none;"), "{head}");
    // No text selection, so a mouse press that left the header cannot turn
    // the next drag on selected text into a native drag.
    assert!(head.contains("-webkit-user-select: none;"), "{head}");
    assert!(head.contains("user-select: none;"), "{head}");
}

#[test]
fn drag_moves_the_panel_by_transform_only_and_snap_back_transitions() {
    let drag = css_rule(".kit-sheet > .kit-sheet-panel[data-kit-sheet-drag]");
    assert!(
        drag.contains("transform: translateY(var(--kit-sheet-drag, 0px));"),
        "{drag}"
    );
    assert!(
        !drag.contains("height") && !drag.contains("padding"),
        "{drag}"
    );
    let idle =
        css_rule(".kit-sheet:not([data-kit-sheet-exit]) > .kit-sheet-panel[data-kit-sheet-drag]");
    assert!(idle.contains("animation: none;"), "{idle}");
    let snap = css_rule(".kit-sheet > .kit-sheet-panel[data-kit-sheet-snap]");
    assert!(
        snap.contains("transition: transform 200ms cubic-bezier(0.2, 0, 0, 1);"),
        "{snap}"
    );
    let reduced = SHEET_CSS
        .rfind("@media (prefers-reduced-motion: reduce)")
        .unwrap();
    assert!(
        SHEET_CSS[reduced..].contains(
            ".kit-sheet > .kit-sheet-panel[data-kit-sheet-snap] {\n    transition: none;"
        ),
        "snap is not instant under reduced motion"
    );
}

/// Snap-back keeps `data-kit-sheet-drag` (only the offset goes to 0), so the
/// `animation: none` rule keeps holding and `kit-sheet-up` cannot restart.
#[test]
fn snap_back_keeps_the_opening_animation_off() {
    let none_rules: Vec<&str> = SHEET_CSS
        .split('}')
        .filter(|rule| rule.contains("animation: none;"))
        .collect();
    assert!(
        none_rules.iter().any(|rule| rule.contains(
            ".kit-sheet:not([data-kit-sheet-exit]) > .kit-sheet-panel[data-kit-sheet-drag]"
        )),
        "{none_rules:?}"
    );
    // Nothing turns the animation back on for a snapped panel.
    let snap = css_rule(".kit-sheet > .kit-sheet-panel[data-kit-sheet-snap]");
    assert!(!snap.contains("animation"), "{snap}");
    assert!(
        !SHEET_CSS.contains("[data-kit-sheet-snap] { animation"),
        "snap must not touch animation"
    );
}
