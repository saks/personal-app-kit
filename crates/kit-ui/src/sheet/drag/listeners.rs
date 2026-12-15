//! Pointer listeners on the handle and header, touch listeners on the body.

use std::rc::Rc;

use wasm_bindgen::JsCast;
use wasm_bindgen::closure::Closure;
use web_sys::{AddEventListenerOptions, Element, Event, EventTarget, PointerEvent, TouchEvent};

use super::dom::{body_scroll, press_target};
use super::{Device, Drag, PressTarget};
use crate::sheet::gesture::{BodyScroll, DragState, Input, Ms, Origin, Px};

type Listener = (&'static str, Closure<dyn FnMut(Event)>);

/// Listeners of one surface, removed on drop.
pub(super) struct Listeners {
    target: EventTarget,
    items: Vec<Listener>,
}

impl Drop for Listeners {
    fn drop(&mut self) {
        for (name, closure) in &self.items {
            let _ = self
                .target
                .remove_event_listener_with_callback(name, closure.as_ref().unchecked_ref());
        }
    }
}

fn listen(
    target: &EventTarget,
    name: &'static str,
    passive: bool,
    handler: impl FnMut(Event) + 'static,
) -> Option<Listener> {
    let closure = Closure::<dyn FnMut(Event)>::new(handler);
    let options = AddEventListenerOptions::new();
    options.set_passive(passive);
    target
        .add_event_listener_with_callback_and_add_event_listener_options(
            name,
            closure.as_ref().unchecked_ref(),
            &options,
        )
        .ok()?;
    Some((name, closure))
}

fn now(event: &Event) -> Ms {
    Ms(event.time_stamp())
}

/// Pointer Events on the handle or the header.
pub(super) fn pointer_listeners(drag: &Rc<Drag>, surface: &Element, origin: Origin) -> Listeners {
    let mut items = Vec::new();
    let target: EventTarget = surface.clone().into();

    let down = {
        let drag = drag.clone();
        let surface = surface.clone();
        move |event: Event| {
            let Ok(event) = event.dyn_into::<PointerEvent>() else {
                return;
            };
            if drag.device.get().is_some() || !event.is_primary() {
                return;
            }
            if press_target(event.target(), &surface) == PressTarget::TextEntry {
                return;
            }
            let state = drag.feed(Input::Down {
                origin,
                x: Px(f64::from(event.client_x())),
                y: Px(f64::from(event.client_y())),
                panel_height: drag.panel_height(),
            });
            if matches!(state, DragState::Pending { .. }) {
                drag.device.set(Some(Device::Pointer(event.pointer_id())));
            }
        }
    };
    let mv = {
        let drag = drag.clone();
        let surface = surface.clone();
        move |event: Event| {
            let Ok(event) = event.dyn_into::<PointerEvent>() else {
                return;
            };
            if drag.device.get() != Some(Device::Pointer(event.pointer_id())) {
                return;
            }
            // A mouse released off the surface sends no `pointerup` here.
            // Its next hover move has no button pressed: end the gesture.
            if event.buttons() == 0 {
                drag.end(Device::Pointer(event.pointer_id()), Input::Cancel);
                return;
            }
            let was_dragging = drag.state.borrow().owns_pointer();
            let state = drag.feed(Input::Move {
                x: Px(f64::from(event.client_x())),
                y: Px(f64::from(event.client_y())),
                t: now(&event),
                body: BodyScroll::AtTop,
            });
            if !was_dragging && state.owns_pointer() {
                let _ = surface.set_pointer_capture(event.pointer_id());
            }
        }
    };
    let up = {
        let drag = drag.clone();
        move |event: Event| {
            let Ok(event) = event.dyn_into::<PointerEvent>() else {
                return;
            };
            drag.end(
                Device::Pointer(event.pointer_id()),
                Input::Up { t: now(&event) },
            );
        }
    };
    let cancel = {
        let drag = drag.clone();
        move |event: Event| {
            let Ok(event) = event.dyn_into::<PointerEvent>() else {
                return;
            };
            drag.end(Device::Pointer(event.pointer_id()), Input::Cancel);
        }
    };
    items.extend(listen(&target, "pointerdown", true, down));
    items.extend(listen(&target, "pointermove", true, mv));
    items.extend(listen(&target, "pointerup", true, up));
    items.extend(listen(&target, "pointercancel", true, cancel));
    Listeners { target, items }
}

/// Touch Events on the body.
pub(super) fn touch_listeners(drag: &Rc<Drag>, body: &Element) -> Listeners {
    let mut items = Vec::new();
    let target: EventTarget = body.clone().into();
    let start = {
        let drag = drag.clone();
        let body = body.clone();
        move |event: Event| {
            let Ok(event) = event.dyn_into::<TouchEvent>() else {
                return;
            };
            if drag.device.get().is_some() || event.touches().length() != 1 {
                return;
            }
            let Some(touch) = event.changed_touches().get(0) else {
                return;
            };
            if press_target(event.target(), &body) == PressTarget::TextEntry {
                return;
            }
            let state = drag.feed(Input::Down {
                origin: Origin::Body,
                x: Px(f64::from(touch.client_x())),
                y: Px(f64::from(touch.client_y())),
                panel_height: drag.panel_height(),
            });
            if matches!(state, DragState::Pending { .. }) {
                drag.device.set(Some(Device::Touch(touch.identifier())));
            }
        }
    };
    let mv = {
        let drag = drag.clone();
        let body = body.clone();
        move |event: Event| {
            let Ok(event) = event.dyn_into::<TouchEvent>() else {
                return;
            };
            if event.touches().length() != 1 {
                return;
            }
            let Some(Device::Touch(id)) = drag.device.get() else {
                return;
            };
            let Some(touch) = find_touch(&event, id) else {
                return;
            };
            let state = drag.feed(Input::Move {
                x: Px(f64::from(touch.client_x())),
                y: Px(f64::from(touch.client_y())),
                t: now(&event),
                body: body_scroll(&body),
            });
            if state.owns_pointer() && event.cancelable() {
                event.prevent_default();
            }
        }
    };
    let end = {
        let drag = drag.clone();
        move |event: Event| {
            let Ok(event) = event.dyn_into::<TouchEvent>() else {
                return;
            };
            let Some(Device::Touch(id)) = drag.device.get() else {
                return;
            };
            if find_touch(&event, id).is_some() {
                drag.end(Device::Touch(id), Input::Up { t: now(&event) });
            }
        }
    };
    let cancel = {
        let drag = drag.clone();
        move |event: Event| {
            let Ok(event) = event.dyn_into::<TouchEvent>() else {
                return;
            };
            let Some(Device::Touch(id)) = drag.device.get() else {
                return;
            };
            if find_touch(&event, id).is_some() {
                drag.end(Device::Touch(id), Input::Cancel);
            }
        }
    };
    items.extend(listen(&target, "touchstart", true, start));
    items.extend(listen(&target, "touchmove", false, mv));
    items.extend(listen(&target, "touchend", true, end));
    items.extend(listen(&target, "touchcancel", true, cancel));
    Listeners { target, items }
}

fn find_touch(event: &TouchEvent, id: i32) -> Option<web_sys::Touch> {
    let list = event.changed_touches();
    (0..list.length())
        .filter_map(|i| list.get(i))
        .find(|touch| touch.identifier() == id)
}
