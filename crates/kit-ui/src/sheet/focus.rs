//! Focus on open and on close. A missing ref or document is a silent no-op.

use wasm_bindgen::JsCast;
use web_sys::{FocusOptions, HtmlElement};
use yew::NodeRef;

use crate::overlay::first_focusable;

/// What the sheet focuses on open, unless a child already took focus. If the
/// target resolves to nothing, the panel itself (`tabindex="-1"`) gets focus.
///
/// Choose explicitly per sheet: the default raises the on-screen keyboard on
/// touch when the first control is a text field. A sheet that must not (for
/// example a tag picker) passes `Exactly(body)` with a `tabindex="-1"` body.
#[derive(Clone, PartialEq, Default)]
pub enum InitialFocus {
    /// The first focusable element in the panel.
    #[default]
    FirstFocusable,
    /// The node's first focusable descendant, or the node itself. An unset ref
    /// falls back to the first focusable element in the panel.
    FirstIn(NodeRef),
    /// The node itself. An unset ref falls back to the first focusable element
    /// in the panel.
    Exactly(NodeRef),
}

/// Where focus goes when the sheet unmounts (with `preventScroll`). A target
/// that is gone or inside an `inert` subtree leaves focus where it is.
#[derive(Clone, PartialEq, Default)]
pub enum ReturnFocus {
    /// Whatever had focus when the sheet opened.
    #[default]
    Previous,
    /// This node (for example the button that opened the sheet).
    To(NodeRef),
}

pub(crate) fn active_element() -> Option<HtmlElement> {
    web_sys::window()?
        .document()?
        .active_element()?
        .dyn_into::<HtmlElement>()
        .ok()
}

/// Applies `initial` inside `panel` on open.
pub(crate) fn focus_on_open(panel: &NodeRef, initial: &InitialFocus) {
    let Some(panel) = panel.cast::<HtmlElement>() else {
        return;
    };
    if active_element().is_some_and(|active| panel.contains(Some(active.as_ref()))) {
        return;
    }
    let target = match initial {
        InitialFocus::FirstFocusable => None,
        InitialFocus::FirstIn(node) => node
            .cast::<HtmlElement>()
            .map(|root| first_focusable(&root).unwrap_or(root)),
        InitialFocus::Exactly(node) => node.cast::<HtmlElement>(),
    }
    .or_else(|| first_focusable(&panel))
    .unwrap_or(panel);
    let _ = target.focus();
}

/// Applies `return_focus` on close; `previous` is what had focus on open.
pub(crate) fn focus_on_close(return_focus: &ReturnFocus, previous: Option<HtmlElement>) {
    let target = match return_focus {
        ReturnFocus::Previous => previous,
        ReturnFocus::To(node) => node.cast::<HtmlElement>(),
    };
    let Some(target) = target else {
        return;
    };
    let reachable = target.is_connected()
        && target
            .closest("[inert]")
            .is_ok_and(|inert_ancestor| inert_ancestor.is_none());
    if !reachable {
        return;
    }
    let options = FocusOptions::new();
    options.set_prevent_scroll(true);
    let _ = target.focus_with_options(&options);
}
