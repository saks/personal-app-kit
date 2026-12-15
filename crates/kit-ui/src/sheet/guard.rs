//! The unsaved-input guard: when a sheet holds [`Edits::Unsaved`], a guarded
//! dismissal (backdrop, Escape / Android Back, swipe, the app's close control)
//! asks the app instead of closing. The app renders the question itself (for
//! example its own Alert sheet) and answers through the [`PendingDismiss`] it
//! receives. Programmatic (Save, confirm) is never guarded.
//!
//! The decision is pure ([`check`]); Dismisser::request applies it before the
//! exit runs.

use std::cell::{Cell, RefCell};
use std::rc::{Rc, Weak};

use yew::prelude::*;

use super::dismiss::DismissReason;

/// Whether the sheet holds input the user would lose. The app derives it from
/// its typed draft compared with the saved value (parse, don't validate),
/// never from a bool flag.
#[derive(Clone, PartialEq, Default)]
pub enum Edits {
    /// Dismissals close the sheet as usual.
    #[default]
    Clean,
    /// Guarded dismissals call this with a [`PendingDismiss`] instead of
    /// closing.
    Unsaved(Callback<PendingDismiss>),
}

/// Whether the sheet holds unsaved input.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(crate) enum EditsKind {
    Clean,
    Unsaved,
}

impl Edits {
    pub(crate) const fn kind(&self) -> EditsKind {
        match self {
            Self::Clean => EditsKind::Clean,
            Self::Unsaved(_) => EditsKind::Unsaved,
        }
    }
}

/// Whether a guarded question is waiting for an answer.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(crate) enum QuestionState {
    None,
    Outstanding,
}

/// Whether a dismissal with this reason asks on an unsaved sheet.
const fn is_guarded(reason: DismissReason) -> bool {
    match reason {
        DismissReason::Backdrop
        | DismissReason::Escape
        | DismissReason::Swipe
        | DismissReason::CloseButton => true,
        DismissReason::Programmatic => false,
    }
}

/// What the guard does with a dismissal request.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(crate) enum GuardCheck {
    /// Close as usual.
    Close,
    /// Ask the app: create a [`PendingDismiss`] and emit it.
    Ask,
    /// A question is already outstanding: do nothing.
    Ignore,
}

/// Pure guard decision for a request while the sheet is open.
pub(crate) const fn check(
    edits: EditsKind,
    reason: DismissReason,
    question: QuestionState,
) -> GuardCheck {
    match (edits, is_guarded(reason), question) {
        (EditsKind::Clean, _, _) | (_, false, _) => GuardCheck::Close,
        (EditsKind::Unsaved, true, QuestionState::Outstanding) => GuardCheck::Ignore,
        (EditsKind::Unsaved, true, QuestionState::None) => GuardCheck::Ask,
    }
}

/// The sheet's guard state, stable across renders.
#[derive(Default)]
pub(crate) struct Guard {
    edits: RefCell<Edits>,
    /// Runs the stopped dismissal unguarded on the latest render's dismisser.
    /// A callback, not the dismisser, so the guard does not hold the
    /// dismisser that holds it. Cleared on unmount.
    discard: RefCell<Option<Callback<DismissReason>>>,
    /// The outstanding question, if any. A Weak, so dropping every
    /// [`PendingDismiss`] clone releases the slot.
    outstanding: RefCell<Weak<Pending>>,
}

impl Guard {
    /// Records this render's props. Called every render.
    pub(crate) fn update(&self, edits: &Edits, discard: Callback<DismissReason>) {
        *self.edits.borrow_mut() = edits.clone();
        *self.discard.borrow_mut() = Some(discard);
    }

    /// Drops the stored discard callback on unmount.
    pub(crate) fn release(&self) {
        *self.discard.borrow_mut() = None;
    }

    fn question(&self) -> QuestionState {
        let outstanding = self
            .outstanding
            .borrow()
            .upgrade()
            .is_some_and(|pending| !pending.done.get());
        if outstanding {
            QuestionState::Outstanding
        } else {
            QuestionState::None
        }
    }

    /// Checks a dismissal request against the current edits.
    pub(crate) fn check(&self, reason: DismissReason) -> GuardCheck {
        let edits = self.edits.borrow().kind();
        check(edits, reason, self.question())
    }

    /// Creates the question for reason and marks it outstanding. The caller
    /// emits it to the Unsaved callback.
    pub(crate) fn ask(self: &Rc<Self>, reason: DismissReason) -> PendingDismiss {
        let pending = Rc::new(Pending {
            reason,
            guard: Rc::downgrade(self),
            done: Cell::new(false),
        });
        *self.outstanding.borrow_mut() = Rc::downgrade(&pending);
        PendingDismiss(pending)
    }

    /// Emits a question to the current Unsaved callback.
    pub(crate) fn emit(&self, pending: PendingDismiss) {
        let callback = match &*self.edits.borrow() {
            Edits::Unsaved(callback) => Some(callback.clone()),
            Edits::Clean => None,
        };
        if let Some(callback) = callback {
            callback.emit(pending);
        }
    }
}

struct Pending {
    reason: DismissReason,
    guard: Weak<Guard>,
    /// Resolved by discard or keep.
    done: Cell<bool>,
}

impl Pending {
    /// Marks the question resolved; false if it already was.
    fn resolve(&self) -> bool {
        if self.done.replace(true) {
            return false;
        }
        if let Some(guard) = self.guard.upgrade() {
            let mut slot = guard.outstanding.borrow_mut();
            if std::ptr::eq(slot.as_ptr(), std::ptr::from_ref(self)) {
                *slot = Weak::new();
            }
        }
        true
    }
}

/// Proof that a guarded dismissal is waiting for the user. Only the kit
/// creates it. Clones share one question; PartialEq compares by identity.
/// One-shot: the first [`discard`](Self::discard) or [`keep`](Self::keep) wins,
/// and later calls, or calls after the sheet unmounts, do nothing.
#[derive(Clone)]
pub struct PendingDismiss(Rc<Pending>);

impl PartialEq for PendingDismiss {
    fn eq(&self, other: &Self) -> bool {
        Rc::ptr_eq(&self.0, &other.0)
    }
}

impl PendingDismiss {
    /// Whether discard or keep already answered this question.
    pub(crate) fn is_resolved(&self) -> bool {
        self.0.done.get()
    }

    /// The dismissal that was stopped.
    pub fn reason(&self) -> DismissReason {
        self.0.reason
    }

    /// Discards the input: runs the stopped dismissal unguarded, so the sheet
    /// plays its normal exit and then emits on_dismiss with the original
    /// reason. The app unmounts the sheet as usual.
    pub fn discard(&self) {
        if !self.0.resolve() {
            return;
        }
        let discard = self
            .0
            .guard
            .upgrade()
            .and_then(|guard| guard.discard.borrow().clone());
        if let Some(discard) = discard {
            discard.emit(self.0.reason);
        }
    }

    /// Keeps the input: the question is answered and the sheet stays as it
    /// was. The next guarded dismissal asks again.
    pub fn keep(&self) {
        self.0.resolve();
    }
}

#[cfg(test)]
mod tests;
