use std::cell::RefCell;
use std::rc::Rc;

use yew::prelude::*;

use super::{Edits, EditsKind, Guard, GuardCheck, PendingDismiss, QuestionState, check};

use crate::sheet::dismiss::DismissReason;
use EditsKind::{Clean, Unsaved};
use QuestionState::{None, Outstanding};

const GUARDED: [DismissReason; 4] = [
    DismissReason::Backdrop,
    DismissReason::Escape,
    DismissReason::Swipe,
    DismissReason::CloseButton,
];

/// A guard on an unsaved sheet. `asked` records every question, `seen` every
/// reason a discard runs unguarded.
fn unsaved(
    asked: &Rc<RefCell<Vec<PendingDismiss>>>,
) -> (Rc<Guard>, Rc<RefCell<Vec<DismissReason>>>) {
    let guard = Rc::new(Guard::default());
    let seen = Rc::new(RefCell::new(Vec::new()));
    let asked_in = asked.clone();
    let edits = Edits::Unsaved(Callback::from(move |pending| {
        asked_in.borrow_mut().push(pending);
    }));
    let recorder = seen.clone();
    guard.update(
        &edits,
        Callback::from(move |reason| recorder.borrow_mut().push(reason)),
    );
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
        assert_eq!(check(Unsaved, reason, None), GuardCheck::Ask, "{reason:?}");
    }
    assert_eq!(
        check(Unsaved, DismissReason::Programmatic, None),
        GuardCheck::Close
    );
}

#[test]
fn clean_never_asks() {
    for reason in GUARDED.into_iter().chain([DismissReason::Programmatic]) {
        assert_eq!(check(Clean, reason, None), GuardCheck::Close, "{reason:?}");
        assert_eq!(
            check(Clean, reason, Outstanding),
            GuardCheck::Close,
            "{reason:?}"
        );
    }
}

#[test]
fn programmatic_never_asks_even_while_a_question_is_outstanding() {
    assert_eq!(
        check(Unsaved, DismissReason::Programmatic, Outstanding),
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
fn discard_runs_the_original_reason_unguarded_exactly_once() {
    for reason in GUARDED {
        let asked = Rc::new(RefCell::new(Vec::new()));
        let (guard, seen) = unsaved(&asked);
        assert_eq!(request(&guard, reason), GuardCheck::Ask);
        let pending = asked.borrow()[0].clone();
        pending.discard();
        assert_eq!(*seen.borrow(), vec![reason]);
        // A second discard does nothing.
        pending.clone().discard();
        assert_eq!(*seen.borrow(), vec![reason]);
    }
}

#[test]
fn discard_after_keep_does_nothing() {
    let asked = Rc::new(RefCell::new(Vec::new()));
    let (guard, seen) = unsaved(&asked);
    request(&guard, DismissReason::Backdrop);
    let pending = asked.borrow()[0].clone();
    pending.keep();
    pending.discard();
    assert!(seen.borrow().is_empty());
}

#[test]
fn discard_after_release_does_nothing() {
    let asked = Rc::new(RefCell::new(Vec::new()));
    let (guard, seen) = unsaved(&asked);
    request(&guard, DismissReason::Swipe);
    let pending = asked.borrow()[0].clone();
    guard.release();
    pending.discard();
    assert!(seen.borrow().is_empty());
    assert!(pending.is_resolved());
}

#[test]
fn edits_kind_follows_the_variant() {
    assert_eq!(Edits::Clean.kind(), Clean);
    assert_eq!(Edits::Unsaved(Callback::noop()).kind(), Unsaved);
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
