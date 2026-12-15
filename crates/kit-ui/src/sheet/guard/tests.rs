use std::cell::RefCell;
use std::rc::Rc;

use yew::prelude::*;

use super::{Edits, Guard, GuardCheck, PendingDismiss, check};
use crate::sheet::dismiss::{DismissReason, Dismisser, Phase};
use crate::sheet::{SheetVariant, Swipe};

const GUARDED: [DismissReason; 4] = [
    DismissReason::Backdrop,
    DismissReason::Escape,
    DismissReason::Swipe,
    DismissReason::CloseButton,
];

/// A dismisser whose on_dismiss records the reasons it receives.
fn dismisser(guard: &Rc<Guard>, seen: &Rc<RefCell<Vec<DismissReason>>>) -> Dismisser {
    let seen = seen.clone();
    Dismisser {
        phase: Rc::new(std::cell::Cell::new(Phase::Open)),
        alive: Rc::new(std::cell::Cell::new(true)),
        modal: NodeRef::default(),
        variant: SheetVariant::Bottom { swipe: Swipe::Off },
        on_dismiss: Callback::from(move |reason| seen.borrow_mut().push(reason)),
        rerender: Callback::noop(),
        guard: guard.clone(),
    }
}

/// A guard on an unsaved sheet that records every question it is asked.
fn unsaved(
    asked: &Rc<RefCell<Vec<PendingDismiss>>>,
) -> (Rc<Guard>, Rc<RefCell<Vec<DismissReason>>>) {
    let guard = Rc::new(Guard::default());
    let seen = Rc::new(RefCell::new(Vec::new()));
    let asked_in = asked.clone();
    let edits = Edits::Unsaved(Callback::from(move |pending| {
        asked_in.borrow_mut().push(pending);
    }));
    guard.update(&edits, dismisser(&guard, &seen));
    (guard, seen)
}

/// Runs a request the way Dismisser::request does, minus the DOM exit.
fn request(guard: &Rc<Guard>, reason: DismissReason) -> GuardCheck {
    let result = guard.check(reason);
    if result == GuardCheck::Ask {
        let pending = guard.ask(reason);
        guard.emit(pending);
    }
    result
}

#[test]
fn guarded_reason_table() {
    for reason in GUARDED {
        assert_eq!(check(true, reason, false), GuardCheck::Ask, "{reason:?}");
    }
    assert_eq!(
        check(true, DismissReason::Programmatic, false),
        GuardCheck::Close
    );
}

#[test]
fn clean_never_asks() {
    for reason in GUARDED.into_iter().chain([DismissReason::Programmatic]) {
        assert_eq!(check(false, reason, false), GuardCheck::Close, "{reason:?}");
        assert_eq!(check(false, reason, true), GuardCheck::Close, "{reason:?}");
    }
}

#[test]
fn programmatic_never_asks_even_while_a_question_is_outstanding() {
    assert_eq!(
        check(true, DismissReason::Programmatic, true),
        GuardCheck::Close
    );
}

#[test]
fn edits_default_is_clean() {
    assert!(Edits::default() == Edits::Clean);
}

#[test]
fn second_request_while_outstanding_does_nothing() {
    let asked = Rc::new(RefCell::new(Vec::new()));
    let (guard, _) = unsaved(&asked);
    assert_eq!(request(&guard, DismissReason::Backdrop), GuardCheck::Ask);
    assert_eq!(request(&guard, DismissReason::Escape), GuardCheck::Ignore);
    assert_eq!(request(&guard, DismissReason::Swipe), GuardCheck::Ignore);
    assert_eq!(asked.borrow().len(), 1);
    assert_eq!(asked.borrow()[0].reason(), DismissReason::Backdrop);
}

#[test]
fn after_keep_the_next_request_asks_again() {
    let asked = Rc::new(RefCell::new(Vec::new()));
    let (guard, seen) = unsaved(&asked);
    assert_eq!(request(&guard, DismissReason::Escape), GuardCheck::Ask);
    let first = asked.borrow()[0].clone();
    first.keep();
    // Resolved, even though the app still holds the token.
    assert_eq!(request(&guard, DismissReason::CloseButton), GuardCheck::Ask);
    assert_eq!(asked.borrow().len(), 2);
    assert!(first != asked.borrow()[1]);
    // The old token is spent: its discard does nothing.
    first.discard();
    assert!(seen.borrow().is_empty());
}

#[test]
fn a_dropped_token_releases_the_slot() {
    let asked = Rc::new(RefCell::new(Vec::new()));
    let (guard, _) = unsaved(&asked);
    assert_eq!(request(&guard, DismissReason::Backdrop), GuardCheck::Ask);
    let held = asked.borrow()[0].clone();
    asked.borrow_mut().clear();
    // One clone is still held.
    assert_eq!(request(&guard, DismissReason::Backdrop), GuardCheck::Ignore);
    drop(held);
    assert_eq!(request(&guard, DismissReason::Backdrop), GuardCheck::Ask);
    assert_eq!(asked.borrow().len(), 1);
}

#[test]
fn discard_resolves_the_question_once_with_the_original_reason() {
    // The exit itself calls web_sys, which host tests cannot run; that
    // discard reaches on_dismiss with the original reason is covered by the
    // app e2e.
    for reason in GUARDED {
        let asked = Rc::new(RefCell::new(Vec::new()));
        let (guard, _) = unsaved(&asked);
        assert_eq!(request(&guard, reason), GuardCheck::Ask);
        let pending = asked.borrow()[0].clone();
        assert_eq!(pending.reason(), reason);
        assert!(!pending.is_resolved());
        // Unmounted: discard resolves without running the exit.
        guard.release();
        pending.discard();
        assert!(pending.is_resolved());
        assert!(pending.clone().is_resolved());
    }
}

#[test]
fn keep_after_unmount_is_harmless() {
    let asked = Rc::new(RefCell::new(Vec::new()));
    let (guard, seen) = unsaved(&asked);
    request(&guard, DismissReason::Escape);
    let pending = asked.borrow()[0].clone();
    drop(guard);
    pending.keep();
    pending.discard();
    assert!(seen.borrow().is_empty());
    assert!(pending.is_resolved());
}

#[test]
fn pending_compares_by_identity() {
    let asked = Rc::new(RefCell::new(Vec::new()));
    let (guard, _) = unsaved(&asked);
    request(&guard, DismissReason::Escape);
    let pending = asked.borrow()[0].clone();
    assert!(pending == pending.clone());
}
