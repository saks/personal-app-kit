//! DOM adapter for swipe-down: turns pointer and touch events into
//! [`gesture::Input`]s, feeds them to the pure [`gesture::step`], and applies
//! the [`gesture::Effect`]s (the `--kit-sheet-drag` variable, the snap-back
//! transition, `Dismisser::request(DismissReason::Swipe)`). It holds no
//! gesture logic.
//!
//! Handle and header use Pointer Events (touch, pen, mouse). The body uses
//! Touch Events, because with `touch-action: auto` the browser takes over a
//! vertical pan on a scrollable body and fires `pointercancel`.

mod dom;
mod listeners;
mod settle;

use std::cell::{Cell, RefCell};
use std::rc::Rc;

use wasm_bindgen::JsCast;
use web_sys::HtmlElement;
use yew::prelude::*;

use super::SheetVariant;
use super::Swipe;
use super::dismiss::{DismissReason, Dismisser, Keyboard, Phase, Question, Request};
use super::gesture::{DragState, Effect, Gate, Input, Px, step};
use dom::{DRAG_ATTR, DRAG_VAR, SNAP_ATTR, clear_snap, listen_snap_end, snap_back};
use listeners::{Listeners, pointer_listeners, touch_listeners};

/// Which input device drives a gesture.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(super) enum Device {
    Pointer(i32),
    Touch(i32),
}

/// Whether a press landed on a text-entry control.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(super) enum PressTarget {
    TextEntry,
    Other,
}

/// Shared drag state of one mounted sheet.
pub(super) struct Drag {
    dismisser: Dismisser,
    panel: NodeRef,
    pub(super) state: RefCell<DragState>,
    pub(super) device: Cell<Option<Device>>,
}

impl Drag {
    pub(super) fn panel(&self) -> Option<HtmlElement> {
        self.panel.cast::<HtmlElement>()
    }

    fn gate(&self) -> Gate {
        if self.dismisser.phase.get() == Phase::Exiting {
            Gate::Exiting
        } else if self.dismisser.keyboard() == Keyboard::Up {
            Gate::KeyboardUp
        } else {
            Gate::Enabled
        }
    }

    pub(super) fn panel_height(&self) -> Px {
        Px(self.panel().map_or(0.0, |panel| {
            panel
                .unchecked_ref::<web_sys::Element>()
                .get_bounding_client_rect()
                .height()
        }))
    }

    pub(super) fn feed(&self, input: Input) -> DragState {
        let before = self.state.borrow().clone();
        let (after, effect) = step(before, input, self.gate());
        *self.state.borrow_mut() = after.clone();
        self.apply(&after, effect);
        after
    }

    fn apply(&self, state: &DragState, effect: Effect) {
        let Some(panel) = self.panel() else {
            return;
        };
        match effect {
            Effect::None | Effect::Release => {}
            Effect::Follow(offset) => {
                clear_snap(&panel);
                let _ = panel.set_attribute(DRAG_ATTR, "");
                let _ = panel
                    .style()
                    .set_property(DRAG_VAR, &format!("{}px", offset.0));
            }
            Effect::SnapBack => {
                if matches!(state, DragState::Spent) {
                    snap_back(&panel);
                }
            }
            Effect::Dismiss => {
                let _ = panel.remove_attribute(SNAP_ATTR);
                match self.dismisser.request(DismissReason::Swipe) {
                    // The guard stopped it: settle back to the open position.
                    // A guarded swipe's question shows once the panel settled.
                    Request::Guarded(Question::AfterSettle(pending)) => {
                        snap_back(&panel);
                        settle::ask_after_settle(&self.dismisser, &panel, pending);
                    }
                    Request::Guarded(Question::Asked) => snap_back(&panel),
                    Request::Exiting | Request::Ignored => {}
                }
                // The drag transform stays on the panel while exiting, so
                // `kit-sheet-down` (no `from`) starts from the drag offset.
                // The attribute stays until unmount, so a sheet that is kept
                // mounted and reopens starts from its open position.
            }
        }
    }

    /// Ends the gesture tracked by `device` with `input` (Up or Cancel).
    pub(super) fn end(&self, device: Device, input: Input) {
        if self.device.get() != Some(device) {
            return;
        }
        self.feed(input);
        self.device.set(None);
        // A settled gesture is over; the next Down starts fresh.
        if matches!(*self.state.borrow(), DragState::Spent) {
            *self.state.borrow_mut() = DragState::Idle;
        }
    }
}

/// Wires swipe-down for a `Bottom { swipe: Swipe::Dismiss }` sheet. Other
/// sheets get no listeners. Listeners attach once the panel is in the DOM.
#[hook]
pub(crate) fn use_drag(variant: &SheetVariant, panel: NodeRef, dismisser: Dismisser) {
    let enabled = matches!(
        variant,
        SheetVariant::Bottom {
            swipe: Swipe::Dismiss
        }
    );
    // A sheet kept mounted after a swipe dismiss reopens on the next tick;
    // drop the leftover drag offset so it reopens at its open position.
    let reopen_panel = panel.clone();
    let reopen_dismisser = dismisser.clone();
    let was_exiting = use_mut_ref(|| false);
    use_effect(move || {
        let exiting = reopen_dismisser.phase.get() == Phase::Exiting;
        let reopened = *was_exiting.borrow() && !exiting;
        *was_exiting.borrow_mut() = exiting;
        if reopened && let Some(panel) = reopen_panel.cast::<HtmlElement>() {
            let _ = panel.remove_attribute(DRAG_ATTR);
            let _ = panel.style().remove_property(DRAG_VAR);
        }
    });
    use_effect_with(enabled, move |enabled| {
        let mut listeners: Vec<Listeners> = Vec::new();
        if *enabled && let Some(root) = panel.cast::<web_sys::Element>() {
            let drag = Rc::new(Drag {
                dismisser,
                panel: panel.clone(),
                state: RefCell::new(DragState::Idle),
                device: Cell::new(None),
            });
            for (selector, origin) in [
                (".kit-sheet-handle", super::gesture::Origin::Handle),
                (".kit-sheet-head", super::gesture::Origin::Header),
            ] {
                if let Ok(Some(surface)) = root.query_selector(selector) {
                    listeners.push(pointer_listeners(&drag, &surface, origin));
                }
            }
            if let Ok(Some(body)) = root.query_selector(".kit-sheet-body") {
                listeners.push(touch_listeners(&drag, &body));
            }
        }
        let snap_end = panel
            .cast::<web_sys::Element>()
            .and_then(|p| listen_snap_end(&p));
        move || {
            drop(listeners);
            drop(snap_end);
        }
    });
}
