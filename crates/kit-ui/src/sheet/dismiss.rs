//! The one dismissal path: every request (backdrop, Escape, [`SheetHandle`])
//! goes through `Dismisser::request` with a [`DismissReason`], so a later
//! guard can answer before the exit runs. The decisions themselves are pure
//! functions over typed inputs.

use std::cell::Cell;
use std::rc::Rc;

use wasm_bindgen::JsCast;
use wasm_bindgen::closure::Closure;
use web_sys::Element;
use yew::prelude::*;

use super::SheetVariant;
use super::guard::{Guard, GuardCheck, PendingDismiss};

/// Why the sheet asks to close. Android Back arrives as [`DismissReason::Escape`].
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum DismissReason {
    /// A tap on the `Bottom` backdrop.
    Backdrop,
    /// Escape or Android Back on the topmost sheet.
    Escape,
    /// Swipe-down on a `Bottom { swipe: Swipe::Dismiss }` sheet.
    Swipe,
    /// The app's own close control (✕ or Cancel), through
    /// [`SheetHandle::request_dismiss`](super::SheetHandle::request_dismiss). Animated like `Backdrop` and
    /// `Escape`, and it closes even while the keyboard is up (no blur first).
    CloseButton,
    /// The app closes the sheet after an action (for example after Save):
    /// `on_dismiss` fires at once, with no exit animation.
    Programmatic,
}

/// What Escape (and Android Back) does on the topmost sheet once the keyboard
/// is down. While the keyboard is up, Escape only blurs the focused field.
#[derive(Clone, PartialEq, Default)]
pub enum SheetEscape {
    /// Dismiss with [`DismissReason::Escape`].
    #[default]
    Dismiss,
    /// The callback gets the key and decides: it handles it (for example clears
    /// a search field and the sheet stays), or closes the sheet with the exit
    /// animation by calling
    /// `handle.request_dismiss(DismissReason::Escape)` on the sheet's
    /// [`SheetHandle`](super::SheetHandle). The sheet does not dismiss on its own.
    Custom(Callback<()>),
}

mod rules;

pub(crate) use rules::*;
#[cfg(test)]
pub(crate) use rules::{backdrop_down, is_backdrop_tap, keyboard_from_inset};

/// Dismissal state shared by the sheet's handlers. Cheap to clone.
#[derive(Clone)]
pub(crate) struct Dismisser {
    pub phase: Rc<Cell<Phase>>,
    pub alive: Rc<Cell<bool>>,
    pub modal: NodeRef,
    pub variant: SheetVariant,
    pub on_dismiss: Callback<DismissReason>,
    pub rerender: Callback<()>,
    pub guard: Rc<Guard>,
}

/// What a dismissal request did.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(crate) enum Request {
    /// The exit started (or `on_dismiss` fired at once).
    Exiting,
    /// The unsaved-input guard stopped it: the sheet stays open and the app
    /// got (or already has) a question.
    Guarded,
    /// Nothing happened: the sheet is already exiting.
    Ignored,
}

impl Dismisser {
    /// Asks to close with `reason`. On an open sheet with unsaved edits, a
    /// guarded reason asks the app instead (see `guard`).
    pub fn request(&self, reason: DismissReason) -> Request {
        if self.phase.get() == Phase::Exiting {
            return Request::Ignored;
        }
        match self.guard.check(reason) {
            GuardCheck::Close => {}
            GuardCheck::Ignore => return Request::Guarded,
            GuardCheck::Ask => {
                let pending = self.guard.ask(reason);
                self.ask_after_settle(reason, pending);
                return Request::Guarded;
            }
        }
        self.request_unguarded(reason);
        Request::Exiting
    }

    /// Emits the question. After a swipe the panel first settles back to its
    /// open position (200 ms, instant under reduced motion), then the
    /// question shows. A question resolved or dropped meanwhile is not shown.
    fn ask_after_settle(&self, reason: DismissReason, pending: PendingDismiss) {
        let delay = match (reason, motion()) {
            (DismissReason::Swipe, Motion::Full) => Some(SWIPE_SETTLE_MS),
            _ => None,
        };
        let (Some(delay), Some(window)) = (delay, web_sys::window()) else {
            self.guard.emit(pending);
            return;
        };
        let guard = self.guard.clone();
        let alive = self.alive.clone();
        let later = Closure::once_into_js(move || {
            if alive.get() && !pending.is_resolved() {
                guard.emit(pending);
            }
        });
        // On error the closure (and its token) is dropped with the Err, which
        // releases the slot, so the next request asks again.
        let _ = window
            .set_timeout_with_callback_and_timeout_and_arguments_0(later.unchecked_ref(), delay);
    }

    /// Starts the exit for `reason` without consulting the guard (unless one
    /// is running) and emits `on_dismiss` when it ends. Input is ignored
    /// meanwhile.
    pub(crate) fn request_unguarded(&self, reason: DismissReason) {
        if self.phase.get() == Phase::Exiting {
            return;
        }
        match exit_for(&self.variant, reason, motion()) {
            Exit::Now => self.on_dismiss.emit(reason),
            Exit::AfterMs(ms) => {
                self.phase.set(Phase::Exiting);
                self.rerender.emit(());
                let Some(window) = web_sys::window() else {
                    self.on_dismiss.emit(reason);
                    return;
                };
                let this = self.clone();
                let later = Closure::once_into_js(move || {
                    if this.alive.get() {
                        this.on_dismiss.emit(reason);
                        this.reopen_if_still_mounted();
                    }
                });
                if window
                    .set_timeout_with_callback_and_timeout_and_arguments_0(
                        later.unchecked_ref(),
                        ms,
                    )
                    .is_err()
                {
                    self.on_dismiss.emit(reason);
                }
            }
        }
    }

    /// One tick after `on_dismiss`: if the app kept the sheet mounted, leave
    /// the exit state so the UI is not frozen with the panel off-screen.
    fn reopen_if_still_mounted(&self) {
        let Some(window) = web_sys::window() else {
            return;
        };
        let this = self.clone();
        let tick = Closure::once_into_js(move || {
            if after_exit(this.alive.get()) == AfterExit::Reopen {
                this.phase.set(Phase::Open);
                this.rerender.emit(());
            }
        });
        let _ =
            window.set_timeout_with_callback_and_timeout_and_arguments_0(tick.unchecked_ref(), 0);
    }

    pub fn keyboard(&self) -> Keyboard {
        let Some(modal) = self.modal.cast::<Element>() else {
            return Keyboard::Down;
        };
        web_sys::window()
            .and_then(|window| window.get_computed_style(&modal).ok().flatten())
            .and_then(|style| style.get_property_value("--ime-bottom").ok())
            .map_or(Keyboard::Down, |value| keyboard_from_inset(&value))
    }

    /// Escape or Android Back on the topmost sheet.
    pub fn escape(&self, escape: &SheetEscape) {
        match escape_outcome(self.phase.get(), self.keyboard(), escape) {
            EscapeOutcome::Ignore => {}
            EscapeOutcome::BlurField => blur_active(),
            EscapeOutcome::Dismiss => {
                self.request(DismissReason::Escape);
            }
            EscapeOutcome::Custom(on_escape) => on_escape.emit(()),
        }
    }
}

#[cfg(test)]
mod tests;
