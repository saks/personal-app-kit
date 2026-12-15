//! Panel styling for a drag, snap-back and the text-entry check.

use wasm_bindgen::JsCast;
use wasm_bindgen::closure::Closure;
use web_sys::Event;
use web_sys::{Element, EventTarget, HtmlElement};

use super::PressTarget;
use crate::keyboard::field::{EntryKind, entry_kind};

/// Snap-back transition fallback when `transitionend` never fires.
pub(super) const SNAP_FALLBACK_MS: i32 = 250;
pub(super) const DRAG_VAR: &str = "--kit-sheet-drag";
pub(super) const DRAG_ATTR: &str = "data-kit-sheet-drag";
pub(super) const SNAP_ATTR: &str = "data-kit-sheet-snap";
const TEXT_ENTRY_CANDIDATE: &str = "input, textarea, [contenteditable]";

pub(super) fn clear_snap(panel: &HtmlElement) {
    let _ = panel.remove_attribute(SNAP_ATTR);
}

/// Eases the drag offset back to 0 (open). Instant under reduced motion
/// (CSS), where the offset just becomes 0.
pub(super) fn snap_back(panel: &HtmlElement) {
    // Keep `data-kit-sheet-drag`: removing it would bring `kit-sheet-up`
    // back and replay the opening animation. The drag offset eases to 0
    // instead. The attribute is cleared when the sheet reopens.
    let _ = panel.style().set_property(DRAG_VAR, "0px");
    if reduced_motion() {
        return;
    }
    let _ = panel.set_attribute(SNAP_ATTR, "");
    if let Some(window) = web_sys::window() {
        let panel = panel.clone();
        let later = Closure::once_into_js(move || clear_snap(&panel));
        let _ = window.set_timeout_with_callback_and_timeout_and_arguments_0(
            later.unchecked_ref(),
            SNAP_FALLBACK_MS,
        );
    }
}

pub(super) fn reduced_motion() -> bool {
    web_sys::window()
        .and_then(|window| {
            window
                .match_media("(prefers-reduced-motion: reduce)")
                .ok()
                .flatten()
        })
        .is_some_and(|query| query.matches())
}

/// `TextEntry` when `target` or an ancestor up to and including `boundary` is
/// a text-entry control, so caret placement and selection keep working.
pub(super) fn press_target(target: Option<EventTarget>, boundary: &Element) -> PressTarget {
    let Some(start) = target.and_then(|t| t.dyn_into::<Element>().ok()) else {
        return PressTarget::Other;
    };
    let Ok(Some(control)) = start.closest(TEXT_ENTRY_CANDIDATE) else {
        return PressTarget::Other;
    };
    if !boundary.contains(Some(&control)) {
        return PressTarget::Other;
    }
    let editable = control.dyn_ref::<HtmlElement>();
    let kind = entry_kind(
        &control.tag_name().to_ascii_lowercase(),
        control.get_attribute("type").as_deref(),
        control.has_attribute("readonly"),
        editable.is_some_and(HtmlElement::is_content_editable),
    );
    if kind == EntryKind::Text {
        PressTarget::TextEntry
    } else {
        PressTarget::Other
    }
}

pub(super) fn body_scroll(body: &web_sys::Element) -> crate::sheet::gesture::BodyScroll {
    use crate::sheet::gesture::BodyScroll;
    if body.scroll_top() <= 0 {
        BodyScroll::AtTop
    } else {
        BodyScroll::Scrolled
    }
}

/// Listens for the snap transition end on `panel` while it is attached.
pub(super) struct SnapEnd {
    panel: Element,
    closure: Closure<dyn FnMut(Event)>,
}

impl Drop for SnapEnd {
    fn drop(&mut self) {
        let _ = self.panel.remove_event_listener_with_callback(
            "transitionend",
            self.closure.as_ref().unchecked_ref(),
        );
    }
}

/// Clears `data-kit-sheet-snap` when the panel's own snap transition ends.
/// The 250 ms timeout in `snap_back` covers a transition that never ends.
pub(super) fn listen_snap_end(panel: &Element) -> Option<SnapEnd> {
    let target = panel.clone();
    let closure = Closure::<dyn FnMut(Event)>::new(move |event: Event| {
        let on_panel = event
            .target()
            .and_then(|t| t.dyn_into::<Element>().ok())
            .is_some_and(|t| t == target);
        if on_panel && let Some(el) = target.dyn_ref::<HtmlElement>() {
            clear_snap(el);
        }
    });
    panel
        .add_event_listener_with_callback("transitionend", closure.as_ref().unchecked_ref())
        .ok()?;
    Some(SnapEnd {
        panel: panel.clone(),
        closure,
    })
}
