//! On-screen keyboard (IME) handling for kit fields and sheets.
//!
//! [`bind`] keeps the CSS variable `--ime-bottom` on `<html>` equal to the
//! height the keyboard covers and scrolls the focused field into view. A
//! `.kit-field`, or a text-entry control inside a `.kit-sheet`
//! ([`crate::sheet::Sheet`]), gets the fallback inset when the keyboard is
//! unmeasured and is revealed on focus and re-measure. While one is focused, a
//! tap on a `.kit-keep-keyboard button`, or on a button, `[role="button"]`, link,
//! checkbox or radio (or a label for one) inside a `.kit-sheet`, keeps that
//! focus (so the keyboard stays up) and still clicks the control. Those class
//! names and the variable are the contract with the app's markup and CSS.

use std::cell::{Cell, RefCell};
use std::rc::Rc;

use wasm_bindgen::JsCast;
use wasm_bindgen::closure::Closure;
use web_sys::{
    AddEventListenerOptions, Document, Event, HtmlElement, PointerEvent, ScrollBehavior,
    ScrollIntoViewOptions, ScrollLogicalPosition, VisualViewport, Window,
};

pub(crate) mod field;

use field::{KeepTarget, Pointer, current_field, ime_cover_px, keep_target, should_click};

const SUPPRESS_CLICK_MS: i32 = 500;

/// Listeners from [`bind`] on `window`, `document` and `visualViewport`.
/// Dropping it removes every one of them; keep it for as long as IME tracking
/// should run (usually the app's lifetime).
#[must_use = "dropping the guard removes the keyboard listeners"]
pub struct ImeGuard {
    window: Window,
    document: Option<Document>,
    viewport: Option<VisualViewport>,
    on_change: Closure<dyn FnMut()>,
    on_pointer_down: Closure<dyn FnMut(PointerEvent)>,
    on_pointer_up: Closure<dyn FnMut(PointerEvent)>,
    on_pointer_cancel: Closure<dyn FnMut(PointerEvent)>,
    on_click: Closure<dyn FnMut(Event)>,
}

struct PendingTouchClick {
    pointer_id: i32,
    button: HtmlElement,
    kind: KeepTarget,
    x: f64,
    y: f64,
}

/// Starts IME tracking until the returned guard is dropped. `None` outside a
/// browser window.
#[must_use = "dropping the guard removes the keyboard listeners"]
pub fn bind() -> Option<ImeGuard> {
    let window = web_sys::window()?;
    let on_change = Closure::wrap(Box::new(|| {
        apply_ime_inset();
        reveal_active();
    }) as Box<dyn FnMut()>);
    let cb = on_change.as_ref().unchecked_ref();
    let _ = window.add_event_listener_with_callback("resize", cb);
    let pending = Rc::new(RefCell::new(None::<PendingTouchClick>));
    let suppress_trusted_click = Rc::new(Cell::new(false));
    let on_pointer_down = Closure::wrap({
        let pending = pending.clone();
        Box::new(move |event: PointerEvent| {
            retain_on_pointer_down(&event, &pending);
        }) as Box<dyn FnMut(PointerEvent)>
    });
    let on_pointer_up = Closure::wrap({
        let pending = pending.clone();
        let suppress_trusted_click = suppress_trusted_click.clone();
        Box::new(move |event: PointerEvent| {
            fire_touch_click(&event, &pending, &suppress_trusted_click);
        }) as Box<dyn FnMut(PointerEvent)>
    });
    let on_pointer_cancel = Closure::wrap({
        let pending = pending.clone();
        Box::new(move |event: PointerEvent| {
            clear_pending(&pending, event.pointer_id());
        }) as Box<dyn FnMut(PointerEvent)>
    });
    let on_click = Closure::wrap({
        let suppress_trusted_click = suppress_trusted_click.clone();
        Box::new(move |event: Event| {
            if event.is_trusted() && suppress_trusted_click.get() {
                event.prevent_default();
                event.stop_immediate_propagation();
                suppress_trusted_click.set(false);
            }
        }) as Box<dyn FnMut(Event)>
    });
    let document = window.document();
    if let Some(doc) = document.as_ref() {
        let _ = doc.add_event_listener_with_callback("focusin", cb);
        let _ = doc.add_event_listener_with_callback("focusout", cb);
        let capture = AddEventListenerOptions::new();
        capture.set_capture(true);
        let _ = doc.add_event_listener_with_callback_and_add_event_listener_options(
            "pointerdown",
            on_pointer_down.as_ref().unchecked_ref(),
            &capture,
        );
        let _ = doc.add_event_listener_with_callback_and_add_event_listener_options(
            "pointerup",
            on_pointer_up.as_ref().unchecked_ref(),
            &capture,
        );
        let _ = doc.add_event_listener_with_callback_and_add_event_listener_options(
            "pointercancel",
            on_pointer_cancel.as_ref().unchecked_ref(),
            &capture,
        );
        let _ = doc.add_event_listener_with_callback_and_add_event_listener_options(
            "click",
            on_click.as_ref().unchecked_ref(),
            &capture,
        );
    }
    let viewport = window.visual_viewport();
    if let Some(viewport) = viewport.as_ref() {
        let _ = viewport.add_event_listener_with_callback("resize", cb);
        let _ = viewport.add_event_listener_with_callback("scroll", cb);
    }
    apply_ime_inset();
    Some(ImeGuard {
        window,
        document,
        viewport,
        on_change,
        on_pointer_down,
        on_pointer_up,
        on_pointer_cancel,
        on_click,
    })
}

impl Drop for ImeGuard {
    fn drop(&mut self) {
        let cb = self.on_change.as_ref().unchecked_ref();
        let _ = self
            .window
            .remove_event_listener_with_callback("resize", cb);
        if let Some(doc) = self.document.as_ref() {
            let _ = doc.remove_event_listener_with_callback("focusin", cb);
            let _ = doc.remove_event_listener_with_callback("focusout", cb);
            let _ = doc.remove_event_listener_with_callback_and_bool(
                "pointerdown",
                self.on_pointer_down.as_ref().unchecked_ref(),
                true,
            );
            let _ = doc.remove_event_listener_with_callback_and_bool(
                "pointerup",
                self.on_pointer_up.as_ref().unchecked_ref(),
                true,
            );
            let _ = doc.remove_event_listener_with_callback_and_bool(
                "pointercancel",
                self.on_pointer_cancel.as_ref().unchecked_ref(),
                true,
            );
            let _ = doc.remove_event_listener_with_callback_and_bool(
                "click",
                self.on_click.as_ref().unchecked_ref(),
                true,
            );
        }
        if let Some(viewport) = self.viewport.as_ref() {
            let _ = viewport.remove_event_listener_with_callback("resize", cb);
            let _ = viewport.remove_event_listener_with_callback("scroll", cb);
        }
    }
}

/// Re-measures the keyboard and scrolls `el` (or its `<label>`) into view.
pub fn reveal_element(el: &HtmlElement) {
    apply_ime_inset();
    scroll_now(el);
    schedule_remeasure();
}

fn retain_on_pointer_down(event: &PointerEvent, pending: &Rc<RefCell<Option<PendingTouchClick>>>) {
    *pending.borrow_mut() = None;
    if !should_retain_field_focus(event) {
        return;
    }
    let Some((button, kind)) = keep_target(event.as_ref()) else {
        return;
    };
    event.prevent_default();
    if event.pointer_type() == "mouse" {
        return;
    }
    *pending.borrow_mut() = Some(PendingTouchClick {
        pointer_id: event.pointer_id(),
        button,
        kind,
        x: f64::from(event.client_x()),
        y: f64::from(event.client_y()),
    });
}

fn fire_touch_click(
    event: &PointerEvent,
    pending: &Rc<RefCell<Option<PendingTouchClick>>>,
    suppress_trusted_click: &Rc<Cell<bool>>,
) {
    let Some(pending_click) = pending.borrow_mut().take() else {
        return;
    };
    if pending_click.pointer_id != event.pointer_id() {
        return;
    }
    let Some((up_button, _)) = keep_target(event.as_ref()) else {
        return;
    };
    if !pending_click.button.is_same_node(Some(up_button.as_ref())) {
        return;
    }
    let moved = (f64::from(event.client_x()) - pending_click.x)
        .hypot(f64::from(event.client_y()) - pending_click.y);
    if !should_click(pending_click.kind, moved) {
        return;
    }
    suppress_trusted_click.set(true);
    up_button.click();
    if let Some(window) = web_sys::window() {
        let suppress_trusted_click = suppress_trusted_click.clone();
        let later = Closure::once_into_js(move || {
            suppress_trusted_click.set(false);
        });
        let _ = window.set_timeout_with_callback_and_timeout_and_arguments_0(
            later.unchecked_ref(),
            SUPPRESS_CLICK_MS,
        );
    }
}

fn clear_pending(pending: &Rc<RefCell<Option<PendingTouchClick>>>, pointer_id: i32) {
    let mut slot = pending.borrow_mut();
    if slot
        .as_ref()
        .is_some_and(|click| click.pointer_id == pointer_id)
    {
        *slot = None;
    }
}

fn should_retain_field_focus(event: &PointerEvent) -> bool {
    event.button() == 0 && pointer() == Pointer::Coarse && current_field().needs_room()
}

fn schedule_remeasure() {
    let Some(window) = web_sys::window() else {
        return;
    };
    for delay in [150, 350] {
        let later = Closure::once_into_js(|| {
            apply_ime_inset();
            reveal_active();
        });
        let _ = window
            .set_timeout_with_callback_and_timeout_and_arguments_0(later.unchecked_ref(), delay);
    }
}

fn apply_ime_inset() {
    let Some(window) = web_sys::window() else {
        return;
    };
    let layout_h = window
        .inner_height()
        .ok()
        .and_then(|value| value.as_f64())
        .unwrap_or(0.0);
    let measured = window
        .visual_viewport()
        .map(|viewport| (layout_h - viewport.height() - viewport.offset_top()).max(0.0))
        .unwrap_or(0.0)
        .max(native_ime_px());
    let covered = ime_cover_px(pointer(), current_field(), measured, layout_h);
    let Some(root) = window.document().and_then(|doc| doc.document_element()) else {
        return;
    };
    let root: HtmlElement = root.unchecked_into();
    let _ = root
        .style()
        .set_property("--ime-bottom", &format!("{covered:.0}px"));
}

fn pointer() -> Pointer {
    let coarse = web_sys::window()
        .and_then(|window| window.match_media("(pointer: coarse)").ok().flatten())
        .is_some_and(|query| query.matches());
    if coarse {
        Pointer::Coarse
    } else {
        Pointer::Fine
    }
}

fn native_ime_px() -> f64 {
    let Some(window) = web_sys::window() else {
        return 0.0;
    };
    let Ok(insets) = js_sys::Reflect::get(&window, &"SafeAreaInsets".into()) else {
        return 0.0;
    };
    if insets.is_undefined() || insets.is_null() {
        return 0.0;
    }
    let Ok(ime) = js_sys::Reflect::get(&insets, &"ime".into()) else {
        return 0.0;
    };
    let Ok(func) = ime.dyn_into::<js_sys::Function>() else {
        return 0.0;
    };
    func.call0(&insets)
        .ok()
        .and_then(|value| value.as_f64())
        .unwrap_or(0.0)
}

fn scroll_now(el: &HtmlElement) {
    let target = el
        .closest("label")
        .ok()
        .flatten()
        .and_then(|node| node.dyn_into::<HtmlElement>().ok())
        .unwrap_or_else(|| el.clone());
    let opts = ScrollIntoViewOptions::new();
    opts.set_block(ScrollLogicalPosition::Nearest);
    opts.set_behavior(ScrollBehavior::Instant);
    target.scroll_into_view_with_scroll_into_view_options(&opts);
}

fn reveal_active() {
    if !current_field().needs_room() {
        return;
    }
    let Some(el) = web_sys::window()
        .and_then(|window| window.document())
        .and_then(|doc| doc.active_element())
        .and_then(|el| el.dyn_into::<HtmlElement>().ok())
    else {
        return;
    };
    scroll_now(&el);
}

#[cfg(test)]
mod tests;
