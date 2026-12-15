use super::{Above, OpenFocus, may_return_focus, needs_panel_focus};

#[test]
fn panel_takes_focus_when_the_target_could_not() {
    assert!(needs_panel_focus(OpenFocus::Outside));
    assert!(!needs_panel_focus(OpenFocus::InPanel));
}

#[test]
fn focus_does_not_return_out_of_a_sheet_still_open_above() {
    assert!(may_return_focus(Above::Nothing));
    assert!(may_return_focus(Above::ContainsTarget));
    assert!(!may_return_focus(Above::ExcludesTarget));
}
