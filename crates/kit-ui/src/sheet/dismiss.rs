//! The one dismissal path: every request goes through [`Dismisser::request`]
//! with a [`DismissReason`], so a later guard can answer before the exit runs.
//! The decisions themselves are pure functions over typed inputs.

use std::cell::Cell;
use std::rc::Rc;

use wasm_bindgen::JsCast;
use wasm_bindgen::closure::Closure;
use web_sys::{Element, HtmlElement};
use yew::prelude::*;

use super::SheetVariant;

/// Why the sheet asks to close. Android Back arrives as [`DismissReason::Escape`].
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum DismissReason {
    /// A tap on the `Bottom` backdrop.
    Backdrop,
    /// Escape or Android Back on the topmost sheet.
    Escape,
    /// Swipe-down. Reserved: nothing emits it yet.
    Swipe,
    /// The app closes the sheet itself. It has no kit exit animation.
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
    /// a search field and the sheet stays), or closes the sheet itself by
    /// unmounting it. The sheet does not dismiss on its own.
    Custom(Callback<()>),
}

/// Whether the on-screen keyboard covers part of the sheet (`--ime-bottom > 0`).
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(crate) enum Keyboard {
    Up,
    Down,
}

/// `prefers-reduced-motion`.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(crate) enum Motion {
    Full,
    Reduced,
}

/// Open, or playing its exit before `on_dismiss`.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(crate) enum Phase {
    Open,
    Exiting,
}

/// When `on_dismiss` fires.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(crate) enum Exit {
    Now,
    AfterMs(i32),
}

/// What an Escape that reaches the sheet does.
#[derive(Clone, PartialEq, Debug)]
pub(crate) enum EscapeOutcome {
    Ignore,
    BlurField,
    Dismiss,
    Custom(Callback<()>),
}

/// What a backdrop `pointerdown` does. Decided at `pointerdown`, because the
/// sheet grows when the keyboard closes.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(crate) enum BackdropDown {
    BlurField,
    Track,
}

/// A tracked backdrop `pointerdown`.
#[derive(Clone, Copy, PartialEq, Debug)]
pub(crate) struct Press {
    pub pointer_id: i32,
    pub x: f64,
    pub y: f64,
}

/// Movement at or above this many px is a drag, not a tap.
pub(crate) const TAP_SLOP_PX: f64 = 8.0;
const BOTTOM_EXIT_MS: i32 = 180;
const ALERT_EXIT_MS: i32 = 120;

pub(crate) fn escape_outcome(
    phase: Phase,
    keyboard: Keyboard,
    escape: &SheetEscape,
) -> EscapeOutcome {
    match (phase, keyboard, escape) {
        (Phase::Exiting, _, _) => EscapeOutcome::Ignore,
        (Phase::Open, Keyboard::Up, _) => EscapeOutcome::BlurField,
        (Phase::Open, Keyboard::Down, SheetEscape::Dismiss) => EscapeOutcome::Dismiss,
        (Phase::Open, Keyboard::Down, SheetEscape::Custom(on_escape)) => {
            EscapeOutcome::Custom(on_escape.clone())
        }
    }
}

pub(crate) const fn backdrop_down(keyboard: Keyboard) -> BackdropDown {
    match keyboard {
        Keyboard::Up => BackdropDown::BlurField,
        Keyboard::Down => BackdropDown::Track,
    }
}

/// A `pointerup` on the backdrop dismisses only after a tracked press by the
/// same pointer that moved less than [`TAP_SLOP_PX`].
pub(crate) fn is_backdrop_tap(press: Option<Press>, pointer_id: i32, x: f64, y: f64) -> bool {
    press.is_some_and(|press| {
        press.pointer_id == pointer_id && (x - press.x).hypot(y - press.y) < TAP_SLOP_PX
    })
}

pub(crate) const fn exit_for(
    variant: &SheetVariant,
    reason: DismissReason,
    motion: Motion,
) -> Exit {
    match (reason, motion) {
        (DismissReason::Programmatic, _) | (_, Motion::Reduced) => Exit::Now,
        (DismissReason::Backdrop | DismissReason::Escape | DismissReason::Swipe, Motion::Full) => {
            match variant {
                SheetVariant::Bottom => Exit::AfterMs(BOTTOM_EXIT_MS),
                SheetVariant::Alert { .. } => Exit::AfterMs(ALERT_EXIT_MS),
            }
        }
    }
}

/// `"12px"` → `Up`; `"0px"`, empty or unparsable → `Down`.
pub(crate) fn keyboard_from_inset(value: &str) -> Keyboard {
    let px = value.trim().trim_end_matches("px").trim().parse::<f64>();
    match px {
        Ok(px) if px > 0.0 => Keyboard::Up,
        _ => Keyboard::Down,
    }
}

/// Dismissal state shared by the sheet's handlers. Cheap to clone.
#[derive(Clone)]
pub(crate) struct Dismisser {
    pub phase: Rc<Cell<Phase>>,
    pub alive: Rc<Cell<bool>>,
    pub modal: NodeRef,
    pub variant: SheetVariant,
    pub on_dismiss: Callback<DismissReason>,
    pub rerender: Callback<()>,
}

impl Dismisser {
    /// Starts the exit for `reason` (unless one is running) and emits
    /// `on_dismiss` when it ends. Input is ignored meanwhile.
    pub fn request(&self, reason: DismissReason) {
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
                let alive = self.alive.clone();
                let on_dismiss = self.on_dismiss.clone();
                let later = Closure::once_into_js(move || {
                    if alive.get() {
                        on_dismiss.emit(reason);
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
            EscapeOutcome::Dismiss => self.request(DismissReason::Escape),
            EscapeOutcome::Custom(on_escape) => on_escape.emit(()),
        }
    }
}

fn motion() -> Motion {
    let reduced = web_sys::window()
        .and_then(|window| {
            window
                .match_media("(prefers-reduced-motion: reduce)")
                .ok()
                .flatten()
        })
        .is_some_and(|query| query.matches());
    if reduced {
        Motion::Reduced
    } else {
        Motion::Full
    }
}

/// Blurs the focused element, which hides the on-screen keyboard.
pub(crate) fn blur_active() {
    if let Some(active) = web_sys::window()
        .and_then(|window| window.document())
        .and_then(|document| document.active_element())
        .and_then(|el| el.dyn_into::<HtmlElement>().ok())
    {
        let _ = active.blur();
    }
}
