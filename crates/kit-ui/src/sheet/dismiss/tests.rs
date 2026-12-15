use std::cell::Cell;
use std::rc::Rc;

use yew::prelude::*;

use super::{
    AfterExit, DismissReason, Dismisser, Exit, Motion, Phase, SheetHandle, after_exit, exit_for,
};
use crate::sheet::SheetVariant;

fn alert() -> SheetVariant {
    SheetVariant::Alert {
        described_by: AttrValue::Static("body"),
    }
}

#[test]
fn close_button_animates_like_backdrop_and_escape() {
    let reason = DismissReason::CloseButton;
    assert_eq!(
        exit_for(&SheetVariant::Bottom, reason, Motion::Full),
        Exit::AfterMs(180)
    );
    assert_eq!(exit_for(&alert(), reason, Motion::Full), Exit::AfterMs(120));
    assert_eq!(
        exit_for(&SheetVariant::Bottom, reason, Motion::Reduced),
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

fn dismisser() -> Dismisser {
    Dismisser {
        phase: Rc::new(Cell::new(Phase::Open)),
        alive: Rc::new(Cell::new(true)),
        modal: NodeRef::default(),
        variant: SheetVariant::Bottom,
        on_dismiss: Callback::noop(),
        rerender: Callback::noop(),
    }
}

#[test]
fn unbound_handle_is_a_no_op() {
    let handle = SheetHandle::default();
    assert!(handle.bound().is_none());
    handle.request_dismiss(DismissReason::CloseButton);
    handle.request_dismiss(DismissReason::Programmatic);
    assert!(handle.bound().is_none());
}

#[test]
fn handle_binds_and_unbinds_the_sheet() {
    let handle = SheetHandle::default();
    handle.bind(dismisser());
    assert!(handle.bound().is_some());
    // Clones share the binding (one handle, passed down or via context).
    assert!(handle.clone().bound().is_some());
    handle.unbind();
    assert!(handle.bound().is_none());
}

#[test]
fn handles_compare_by_identity() {
    let handle = SheetHandle::default();
    assert!(handle == handle.clone());
    assert!(handle != SheetHandle::default());
}
