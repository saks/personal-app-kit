//! While a sheet is mounted: `inert` on everything below its overlay host
//! (the page and earlier overlays, so nested sheets stack) and `overflow:
//! hidden` on `<html>` until the last sheet unmounts, keeping the scroll
//! position. A missing window or document is a silent no-op.
//!
//! `inert` is ref-counted per element ([`InertLedger`]): the first sheet that
//! holds an element sets it, the last one to release it removes it, in any
//! unmount order. An `inert` the app set itself is never touched.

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

/// What [`InertLedger::hold`] did.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum HoldEdge {
    /// First holder: set `inert` now.
    SetInert,
    /// Already held by another sheet: counted, nothing to set.
    Held,
    /// `inert` set by the app: not counted, never removed by the kit.
    AppOwned,
}

/// What [`InertLedger::release`] did.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum ReleaseEdge {
    /// Last holder left: remove `inert` now.
    ClearInert,
    /// Another sheet still holds it.
    Held,
    /// Not in the ledger.
    NotHeld,
}

/// Per-element `inert` hold counts across all mounted sheets.
#[derive(Debug)]
pub(crate) struct InertLedger<K> {
    holds: Vec<(K, u32)>,
}

impl<K: PartialEq> InertLedger<K> {
    pub(crate) const fn new() -> Self {
        Self { holds: Vec::new() }
    }

    /// `already_inert`: the element has `inert` right now.
    pub(crate) fn hold(&mut self, key: K, already_inert: bool) -> HoldEdge {
        if let Some((_, count)) = self.holds.iter_mut().find(|(held, _)| *held == key) {
            *count += 1;
            return HoldEdge::Held;
        }
        if already_inert {
            return HoldEdge::AppOwned;
        }
        self.holds.push((key, 1));
        HoldEdge::SetInert
    }

    pub(crate) fn release(&mut self, key: &K) -> ReleaseEdge {
        let Some(index) = self.holds.iter().position(|(held, _)| held == key) else {
            return ReleaseEdge::NotHeld;
        };
        match self.holds.get_mut(index) {
            Some((_, count)) if *count > 1 => {
                *count -= 1;
                ReleaseEdge::Held
            }
            _ => {
                self.holds.swap_remove(index);
                ReleaseEdge::ClearInert
            }
        }
    }
}

/// An element compared by DOM identity.
struct Node(Element);

impl PartialEq for Node {
    fn eq(&self, other: &Self) -> bool {
        self.0.is_same_node(Some(other.0.as_ref()))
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
    static INERT: RefCell<InertLedger<Node>> = const { RefCell::new(InertLedger::new()) };
}

/// Restores what [`lock`] changed when dropped.
#[must_use = "dropping the guard restores the background"]
pub(crate) struct BackgroundGuard {
    /// Elements this sheet holds in the ledger.
    held: Vec<Element>,
}

/// Makes the background inert and locks page scroll for one sheet whose
/// overlay host is `host`.
pub(crate) fn lock(host: Option<&Element>) -> BackgroundGuard {
    let document = web_sys::window().and_then(|window| window.document());
    let held = document
        .as_ref()
        .map(|document| hold_background(document, host))
        .unwrap_or_default();
    if edge(ScrollLock::acquire) == LockEdge::Lock {
        lock_scroll();
    }
    BackgroundGuard { held }
}

impl Drop for BackgroundGuard {
    fn drop(&mut self) {
        for el in self.held.drain(..) {
            let node = Node(el);
            let edge = INERT.with(|ledger| {
                ledger
                    .try_borrow_mut()
                    .map_or(ReleaseEdge::NotHeld, |mut ledger| ledger.release(&node))
            });
            if edge == ReleaseEdge::ClearInert {
                let _ = node.0.remove_attribute("inert");
            }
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

/// Holds `inert` on each `body` child except the overlay root, and on each
/// overlay host opened before `host`. Returns the elements this sheet holds.
fn hold_background(document: &Document, host: Option<&Element>) -> Vec<Element> {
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
        .filter(|el| {
            let already_inert = el.has_attribute("inert");
            let edge = INERT.with(|ledger| {
                ledger
                    .try_borrow_mut()
                    .map_or(HoldEdge::AppOwned, |mut ledger| {
                        ledger.hold(Node(el.clone()), already_inert)
                    })
            });
            match edge {
                HoldEdge::SetInert => {
                    let _ = el.set_attribute("inert", "");
                    true
                }
                HoldEdge::Held => true,
                HoldEdge::AppOwned => false,
            }
        })
        .collect()
}

#[cfg(test)]
mod tests;
