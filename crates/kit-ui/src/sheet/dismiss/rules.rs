//! Pure dismissal decisions over typed inputs (keyboard, phase, motion),
//! shared by the dismisser, the view and the drag adapter.

use wasm_bindgen::JsCast;
use web_sys::HtmlElement;
use yew::prelude::*;

use super::{DismissReason, SheetEscape};
use crate::sheet::SheetVariant;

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

/// After `on_dismiss` and one more tick: the app unmounted the sheet, or it
/// didn't and the sheet must come back instead of staying frozen mid-exit.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(crate) enum AfterExit {
    Unmounted,
    Reopen,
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
pub(super) const BOTTOM_EXIT_MS: i32 = 180;
const ALERT_EXIT_MS: i32 = 120;
/// Snap-back of a guarded swipe before the question shows; matches the
/// 200 ms `data-kit-sheet-snap` transition in `css/sheet.css`.
pub(super) const SWIPE_SETTLE_MS: i32 = 200;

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
        (
            DismissReason::Backdrop
            | DismissReason::Escape
            | DismissReason::Swipe
            | DismissReason::CloseButton,
            Motion::Full,
        ) => match variant {
            SheetVariant::Bottom { .. } => Exit::AfterMs(BOTTOM_EXIT_MS),
            SheetVariant::Alert { .. } => Exit::AfterMs(ALERT_EXIT_MS),
        },
    }
}

pub(crate) const fn after_exit(alive: bool) -> AfterExit {
    if alive {
        AfterExit::Reopen
    } else {
        AfterExit::Unmounted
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

pub(crate) fn motion() -> Motion {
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
