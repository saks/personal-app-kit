//! The one dismissal path: every request (backdrop, Escape, [`SheetHandle`])
//! goes through `Dismisser::request` with a [`DismissReason`], so a later
//! guard can answer before the exit runs. The decisions themselves are pure
//! functions over typed inputs.

use std::cell::{Cell, RefCell};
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
    /// The app's own close control (✕ or Cancel), through
    /// [`SheetHandle::request_dismiss`]. Animated like `Backdrop` and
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
    /// [`SheetHandle`]. The sheet does not dismiss on its own.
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
        (
            DismissReason::Backdrop
            | DismissReason::Escape
            | DismissReason::Swipe
            | DismissReason::CloseButton,
            Motion::Full,
        ) => match variant {
            SheetVariant::Bottom => Exit::AfterMs(BOTTOM_EXIT_MS),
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

/// Lets app code ask its sheet to close through the same path as the backdrop
/// and Escape. Create it with [`use_sheet_handle`] and pass it as
/// [`SheetProps::handle`](super::SheetProps::handle), or read it inside the
/// sheet's header, body or footer with `use_context::<SheetHandle>()`.
///
/// ```ignore
/// let handle = use_sheet_handle();
/// let close = {
///     let handle = handle.clone();
///     Callback::from(move |_: MouseEvent| handle.request_dismiss(DismissReason::CloseButton))
/// };
/// ```
#[derive(Clone, Default)]
pub struct SheetHandle(Rc<RefCell<Option<Dismisser>>>);

impl PartialEq for SheetHandle {
    fn eq(&self, other: &Self) -> bool {
        Rc::ptr_eq(&self.0, &other.0)
    }
}

impl SheetHandle {
    /// Plays the exit (none under reduced motion or for
    /// [`DismissReason::Programmatic`]), then emits the sheet's `on_dismiss`
    /// with `reason`. A no-op when no sheet is bound or an exit is running.
    pub fn request_dismiss(&self, reason: DismissReason) {
        if let Some(dismisser) = self.bound() {
            dismisser.request(reason);
        }
    }

    /// The sheet's current dismisser, cloned so no borrow is held while it runs.
    pub(crate) fn bound(&self) -> Option<Dismisser> {
        self.0.try_borrow().ok().and_then(|slot| slot.clone())
    }

    pub(crate) fn bind(&self, dismisser: Dismisser) {
        if let Ok(mut slot) = self.0.try_borrow_mut() {
            *slot = Some(dismisser);
        }
    }

    pub(crate) fn unbind(&self) {
        if let Ok(mut slot) = self.0.try_borrow_mut() {
            *slot = None;
        }
    }
}

/// A [`SheetHandle`] owned by the calling component, stable across renders.
#[hook]
pub fn use_sheet_handle() -> SheetHandle {
    (*use_memo((), |_| SheetHandle::default())).clone()
}

#[cfg(test)]
mod tests;
