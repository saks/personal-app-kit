//! Showing a guarded swipe's question once the panel has settled back: on the
//! panel's `transitionend`, or on the snap fallback timer, whichever is first,
//! and only once.

use std::cell::{Cell, RefCell};
use std::rc::Rc;

use wasm_bindgen::JsCast;
use wasm_bindgen::closure::Closure;
use web_sys::{Event, HtmlElement};

use super::super::dismiss::Dismisser;
use super::super::guard::PendingDismiss;
use super::dom::{SNAP_FALLBACK_MS, reduced_motion};

type OnEnd = Closure<dyn FnMut(Event)>;

/// The panel's `transitionend` listener, removed once the question is shown.
struct Listener {
    panel: HtmlElement,
    on_end: OnEnd,
}

impl Drop for Listener {
    fn drop(&mut self) {
        let _ = self.panel.remove_event_listener_with_callback(
            "transitionend",
            self.on_end.as_ref().unchecked_ref(),
        );
    }
}

/// Emits `pending` to the app through the guard once `panel` has settled back
/// after a guarded swipe. Nothing is emitted if the question was answered
/// meanwhile or the sheet unmounted. Under reduced motion the snap is
/// instant, so the question shows at once.
pub(super) fn ask_after_settle(
    dismisser: &Dismisser,
    panel: &HtmlElement,
    pending: PendingDismiss,
) {
    let dismisser = dismisser.clone();
    let show = move || {
        if dismisser.alive.get() && !pending.is_resolved() {
            dismisser.guard.emit(pending.clone());
        }
    };
    if reduced_motion() {
        show();
        return;
    }
    let done = Rc::new(Cell::new(false));
    let listener: Rc<RefCell<Option<Listener>>> = Rc::new(RefCell::new(None));
    let once: Rc<dyn Fn()> = {
        let listener = listener.clone();
        Rc::new(move || {
            if done.replace(true) {
                return;
            }
            // Dropping the listener removes it.
            drop(listener.borrow_mut().take());
            show();
        })
    };
    let target = panel.clone();
    let on_panel_end = {
        let once = once.clone();
        Closure::<dyn FnMut(Event)>::new(move |event: Event| {
            let on_panel = event
                .target()
                .and_then(|t| t.dyn_into::<web_sys::Element>().ok())
                .is_some_and(|t| t == *target.unchecked_ref::<web_sys::Element>());
            if on_panel {
                once();
            }
        })
    };
    if panel
        .add_event_listener_with_callback("transitionend", on_panel_end.as_ref().unchecked_ref())
        .is_ok()
    {
        *listener.borrow_mut() = Some(Listener {
            panel: panel.clone(),
            on_end: on_panel_end,
        });
    }
    let fallback = web_sys::window().is_some_and(|window| {
        let once = once.clone();
        let later = Closure::once_into_js(move || once());
        window
            .set_timeout_with_callback_and_timeout_and_arguments_0(
                later.unchecked_ref(),
                SNAP_FALLBACK_MS,
            )
            .is_ok()
    });
    if !fallback {
        // No timer: show the question now rather than never.
        once();
    }
}
