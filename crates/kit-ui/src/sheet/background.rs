//! While a sheet is mounted: `inert` on everything below its overlay host
//! (the page and earlier overlays, so nested sheets stack) and `overflow:
//! hidden` on `<html>` until the last sheet unmounts, keeping the scroll
//! position. A missing window or document is a silent no-op.

use std::cell::{Cell, RefCell};

use wasm_bindgen::JsCast;
use web_sys::{Document, Element, HtmlElement};

use crate::overlay::OVERLAY_ROOT_ID;

/// How many mounted sheets hold the `<html>` scroll lock.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct ScrollLock {
    count: u32,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum LockEdge {
    /// First holder: lock now.
    Lock,
    /// Last holder left: unlock now.
    Unlock,
    /// Nothing to do.
    Hold,
}

impl ScrollLock {
    pub(crate) const fn new() -> Self {
        Self { count: 0 }
    }

    pub(crate) fn acquire(&mut self) -> LockEdge {
        self.count += 1;
        if self.count == 1 {
            LockEdge::Lock
        } else {
            LockEdge::Hold
        }
    }

    pub(crate) fn release(&mut self) -> LockEdge {
        match self.count {
            0 => LockEdge::Hold,
            1 => {
                self.count = 0;
                LockEdge::Unlock
            }
            _ => {
                self.count -= 1;
                LockEdge::Hold
            }
        }
    }
}

/// `<html>` inline `overflow` and the scroll position from before the lock.
struct Saved {
    overflow: String,
    scroll_y: f64,
}

thread_local! {
    static LOCK: Cell<ScrollLock> = const { Cell::new(ScrollLock::new()) };
    static SAVED: RefCell<Option<Saved>> = const { RefCell::new(None) };
}

/// Restores what [`lock`] changed when dropped.
#[must_use = "dropping the guard restores the background"]
pub(crate) struct BackgroundGuard {
    inert: Vec<Element>,
}

/// Makes the background inert and locks page scroll for one sheet whose
/// overlay host is `host`.
pub(crate) fn lock(host: Option<&Element>) -> BackgroundGuard {
    let document = web_sys::window().and_then(|window| window.document());
    let inert = document
        .as_ref()
        .map(|document| make_background_inert(document, host))
        .unwrap_or_default();
    if edge(ScrollLock::acquire) == LockEdge::Lock {
        lock_scroll();
    }
    BackgroundGuard { inert }
}

impl Drop for BackgroundGuard {
    fn drop(&mut self) {
        for el in self.inert.drain(..) {
            let _ = el.remove_attribute("inert");
        }
        if edge(ScrollLock::release) == LockEdge::Unlock {
            unlock_scroll();
        }
    }
}

fn edge(step: fn(&mut ScrollLock) -> LockEdge) -> LockEdge {
    LOCK.with(|cell| {
        let mut lock = cell.get();
        let edge = step(&mut lock);
        cell.set(lock);
        edge
    })
}

fn html() -> Option<HtmlElement> {
    web_sys::window()?
        .document()?
        .document_element()?
        .dyn_into::<HtmlElement>()
        .ok()
}

fn lock_scroll() {
    let Some(html) = html() else {
        return;
    };
    let style = html.style();
    let overflow = style.get_property_value("overflow").unwrap_or_default();
    let scroll_y = web_sys::window()
        .and_then(|window| window.scroll_y().ok())
        .unwrap_or(0.0);
    SAVED.with(|saved| *saved.borrow_mut() = Some(Saved { overflow, scroll_y }));
    let _ = style.set_property("overflow", "hidden");
}

fn unlock_scroll() {
    let Some(saved) = SAVED.with(|saved| saved.borrow_mut().take()) else {
        return;
    };
    let Some(html) = html() else {
        return;
    };
    let style = html.style();
    let _ = if saved.overflow.is_empty() {
        style.remove_property("overflow").map(drop)
    } else {
        style.set_property("overflow", &saved.overflow)
    };
    if let Some(window) = web_sys::window()
        && window.scroll_y().ok() != Some(saved.scroll_y)
    {
        window.scroll_to_with_x_and_y(window.scroll_x().unwrap_or(0.0), saved.scroll_y);
    }
}

/// Sets `inert` on each `body` child except the overlay root, and on each
/// overlay host opened before `host`. Returns the elements it changed.
fn make_background_inert(document: &Document, host: Option<&Element>) -> Vec<Element> {
    let mut below: Vec<Element> = Vec::new();
    if let Ok(nodes) = document.query_selector_all("body > *") {
        below.extend(
            (0..nodes.length())
                .filter_map(|index| nodes.item(index))
                .filter_map(|node| node.dyn_into::<Element>().ok())
                .filter(|el| el.id() != OVERLAY_ROOT_ID),
        );
    }
    let mut sibling = host.and_then(Element::previous_element_sibling);
    while let Some(el) = sibling {
        sibling = el.previous_element_sibling();
        below.push(el);
    }
    below
        .into_iter()
        .filter(|el| !el.has_attribute("inert"))
        .filter(|el| el.set_attribute("inert", "").is_ok())
        .collect()
}
