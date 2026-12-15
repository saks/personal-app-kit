use yew::prelude::*;

use super::{
    AfterExit, BackdropDown, DismissReason, EscapeOutcome, Exit, Keyboard, Motion, Phase, Press,
    after_exit, backdrop_down, escape_outcome, exit_for, is_backdrop_tap, keyboard_from_inset,
};
use crate::sheet::SheetEscape;
use crate::sheet::{SheetVariant, Swipe};

fn alert() -> SheetVariant {
    SheetVariant::Alert {
        described_by: AttrValue::Static("body"),
    }
}

#[test]
fn close_button_animates_like_backdrop_and_escape() {
    let reason = DismissReason::CloseButton;
    assert_eq!(
        exit_for(
            &SheetVariant::Bottom { swipe: Swipe::Off },
            reason,
            Motion::Full
        ),
        Exit::AfterMs(180)
    );
    assert_eq!(exit_for(&alert(), reason, Motion::Full), Exit::AfterMs(120));
    assert_eq!(
        exit_for(
            &SheetVariant::Bottom { swipe: Swipe::Off },
            reason,
            Motion::Reduced
        ),
        Exit::Now
    );
    assert_eq!(exit_for(&alert(), reason, Motion::Reduced), Exit::Now);
    assert_eq!(
        exit_for(&alert(), DismissReason::Programmatic, Motion::Full),
        Exit::Now
    );
}

#[test]
fn a_sheet_kept_mounted_after_dismiss_reopens() {
    assert_eq!(after_exit(true), AfterExit::Reopen);
    assert_eq!(after_exit(false), AfterExit::Unmounted);
}

#[test]
fn escape_blurs_first_while_the_keyboard_is_up() {
    let custom = Callback::from(|()| ());
    for escape in [SheetEscape::Dismiss, SheetEscape::Custom(custom.clone())] {
        assert_eq!(
            escape_outcome(Phase::Open, Keyboard::Up, &escape),
            EscapeOutcome::BlurField
        );
        assert_eq!(
            escape_outcome(Phase::Exiting, Keyboard::Down, &escape),
            EscapeOutcome::Ignore
        );
        assert_eq!(
            escape_outcome(Phase::Exiting, Keyboard::Up, &escape),
            EscapeOutcome::Ignore
        );
    }
    assert_eq!(
        escape_outcome(Phase::Open, Keyboard::Down, &SheetEscape::Dismiss),
        EscapeOutcome::Dismiss
    );
    assert_eq!(
        escape_outcome(
            Phase::Open,
            Keyboard::Down,
            &SheetEscape::Custom(custom.clone())
        ),
        EscapeOutcome::Custom(custom)
    );
}

#[test]
fn backdrop_press_with_keyboard_up_only_blurs() {
    assert_eq!(backdrop_down(Keyboard::Up), BackdropDown::BlurField);
    assert_eq!(backdrop_down(Keyboard::Down), BackdropDown::Track);
}

#[test]
fn backdrop_tap_needs_same_pointer_and_under_8px() {
    let press = Some(Press {
        pointer_id: 3,
        x: 100.0,
        y: 200.0,
    });
    assert!(is_backdrop_tap(press, 3, 100.0, 200.0));
    assert!(is_backdrop_tap(press, 3, 105.0, 205.0));
    assert!(!is_backdrop_tap(press, 3, 108.0, 200.0));
    assert!(!is_backdrop_tap(press, 3, 100.0, 192.0));
    assert!(!is_backdrop_tap(press, 4, 100.0, 200.0));
    // Pressed in the panel (nothing tracked), released on the backdrop.
    assert!(!is_backdrop_tap(None, 3, 100.0, 200.0));
}

#[test]
fn exit_runs_before_dismiss_unless_reduced_or_programmatic() {
    let bottom = SheetVariant::Bottom { swipe: Swipe::Off };
    for reason in [DismissReason::Backdrop, DismissReason::Escape] {
        assert_eq!(exit_for(&bottom, reason, Motion::Full), Exit::AfterMs(180));
        assert_eq!(exit_for(&alert(), reason, Motion::Full), Exit::AfterMs(120));
        assert_eq!(exit_for(&bottom, reason, Motion::Reduced), Exit::Now);
        assert_eq!(exit_for(&alert(), reason, Motion::Reduced), Exit::Now);
    }
    assert_eq!(
        exit_for(&bottom, DismissReason::Programmatic, Motion::Full),
        Exit::Now
    );
}

#[test]
fn keyboard_is_up_only_for_a_positive_inset() {
    assert_eq!(keyboard_from_inset("340px"), Keyboard::Up);
    assert_eq!(keyboard_from_inset(" 0.5px "), Keyboard::Up);
    assert_eq!(keyboard_from_inset("0px"), Keyboard::Down);
    assert_eq!(keyboard_from_inset(""), Keyboard::Down);
    assert_eq!(keyboard_from_inset("calc(1px)"), Keyboard::Down);
}
