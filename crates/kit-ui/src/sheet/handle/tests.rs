use std::cell::Cell;
use std::rc::Rc;

use yew::prelude::*;

use super::SheetHandle;
use crate::sheet::dismiss::{DismissReason, Dismisser, Phase};
use crate::sheet::{SheetVariant, Swipe};

fn dismisser() -> Dismisser {
    Dismisser {
        phase: Rc::new(Cell::new(Phase::Open)),
        alive: Rc::new(Cell::new(true)),
        modal: NodeRef::default(),
        variant: SheetVariant::Bottom { swipe: Swipe::Off },
        on_dismiss: Callback::noop(),
        rerender: Callback::noop(),
        guard: Rc::new(crate::sheet::guard::Guard::default()),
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
