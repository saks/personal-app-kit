//! Focus on open and on close. A missing ref or document is a silent no-op.

use wasm_bindgen::JsCast;
use web_sys::{Element, FocusOptions, HtmlElement};
use yew::NodeRef;

use crate::overlay::{OVERLAY_HOST_ATTR, OVERLAY_ROOT_ID, first_focusable};

/// What the sheet focuses on open, unless a child already took focus. If the
/// target resolves to nothing, or can't take focus, the panel itself
/// (`tabindex="-1"`) gets focus. Focus on open uses `preventScroll`.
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
/// that is gone, inside an `inert` subtree, or outside an overlay that is
/// still open above it leaves focus where it is.
///
/// Chained sheets (one sheet opens the next and closes itself, for example
/// actions → merge) must pass `To(opener)` on the second sheet: its
/// `Previous` is an element inside the first sheet, which is gone by then.
#[derive(Clone, PartialEq, Default)]
pub enum ReturnFocus {
    /// Whatever had focus when the sheet opened.
    #[default]
    Previous,
    /// This node (for example the button that opened the sheet).
    To(NodeRef),
}

/// After focusing the open target: whether focus actually landed in the panel.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(crate) enum OpenFocus {
    InPanel,
    Outside,
}

/// The topmost overlay still open once this sheet closes, relative to the
/// return-focus target.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(crate) enum Above {
    /// No other overlay is open.
    Nothing,
    /// The topmost remaining overlay contains the target.
    ContainsTarget,
    /// The topmost remaining overlay doesn't contain the target.
    ExcludesTarget,
}

/// Focus the panel when the open target didn't take focus (a ref to a
/// non-focusable node), so focus never stays on the inert page.
pub(crate) const fn needs_panel_focus(open: OpenFocus) -> bool {
    match open {
        OpenFocus::InPanel => false,
        OpenFocus::Outside => true,
    }
}

/// Returning focus must not pull it out of an overlay still open above.
pub(crate) const fn may_return_focus(above: Above) -> bool {
    match above {
        Above::Nothing | Above::ContainsTarget => true,
        Above::ExcludesTarget => false,
    }
}

pub(crate) fn active_element() -> Option<HtmlElement> {
    web_sys::window()?
        .document()?
        .active_element()?
        .dyn_into::<HtmlElement>()
        .ok()
}

fn focus_quietly(el: &HtmlElement) {
    let options = FocusOptions::new();
    options.set_prevent_scroll(true);
    let _ = el.focus_with_options(&options);
}

fn focus_in(panel: &HtmlElement) -> OpenFocus {
    if active_element().is_some_and(|active| panel.contains(Some(active.as_ref()))) {
        OpenFocus::InPanel
    } else {
        OpenFocus::Outside
    }
}

/// Applies `initial` inside `panel` on open.
pub(crate) fn focus_on_open(panel: &NodeRef, initial: &InitialFocus) {
    let Some(panel) = panel.cast::<HtmlElement>() else {
        return;
    };
    if focus_in(&panel) == OpenFocus::InPanel {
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
    .unwrap_or_else(|| panel.clone());
    focus_quietly(&target);
    if needs_panel_focus(focus_in(&panel)) {
        focus_quietly(&panel);
    }
}

/// The topmost overlay host other than `own_host`, relative to `target`.
fn above(target: &HtmlElement, own_host: Option<&Element>) -> Above {
    let Some(root) = web_sys::window()
        .and_then(|window| window.document())
        .and_then(|document| document.get_element_by_id(OVERLAY_ROOT_ID))
    else {
        return Above::Nothing;
    };
    let Ok(hosts) = root.query_selector_all(&format!(":scope > [{OVERLAY_HOST_ATTR}]")) else {
        return Above::Nothing;
    };
    let topmost_other = (0..hosts.length())
        .rev()
        .filter_map(|index| hosts.item(index))
        .filter_map(|node| node.dyn_into::<Element>().ok())
        .find(|host| own_host.is_none_or(|own| !own.is_same_node(Some(host.as_ref()))));
    match topmost_other {
        None => Above::Nothing,
        Some(host) if host.contains(Some(target.as_ref())) => Above::ContainsTarget,
        Some(_) => Above::ExcludesTarget,
    }
}

/// Applies `return_focus` on close; `previous` is what had focus on open and
/// `own_host` is this sheet's overlay host.
pub(crate) fn focus_on_close(
    return_focus: &ReturnFocus,
    previous: Option<HtmlElement>,
    own_host: Option<&Element>,
) {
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
    if reachable && may_return_focus(above(&target, own_host)) {
        focus_quietly(&target);
    }
}

#[cfg(test)]
mod tests;
