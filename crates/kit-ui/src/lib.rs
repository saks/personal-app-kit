//! Logic-only UI hooks shared by the apps' Yew front ends. No markup
//! components, with one named exception: [`sheet::Sheet`], which renders
//! structure, ARIA and behaviour classes only (the look comes from the app).
//! Any further markup component needs its own owner OK.
//!
//! - [`overlay`]: overlay stack (one DOM host per mounted overlay, topmost
//!   handles Escape and Tab), portals.
//! - [`back`]: Android Back as the topmost overlay's Escape while one is open.
//! - [`keyboard`]: on-screen keyboard inset (`--ime-bottom`) and field reveal.
//! - [`pull_refresh`]: pull-to-refresh gesture and its pure offset math.
//! - [`sheet`]: the shared bottom sheet / centred alert (`css/sheet.css`),
//!   with opt-in swipe-down-to-close on `Bottom { swipe: Swipe::Dismiss }` and an
//!   optional unsaved-input guard (`SheetProps::edits`).
//!
//! Warnings go through [`set_warn`] (default: `console.warn`), so the app keeps
//! its own log prefix.

use std::cell::Cell;

pub mod back;
pub mod keyboard;
pub mod overlay;
pub mod pull_refresh;
pub mod sheet;

/// Sink for the kit's warnings, for example a failed Android Back register.
pub type WarnFn = fn(&str);

fn console_warn(message: &str) {
    web_sys::console::warn_1(&wasm_bindgen::JsValue::from_str(message));
}

thread_local! {
    static WARN: Cell<WarnFn> = const { Cell::new(console_warn) };
}

/// Routes the kit's warnings on this thread (the wasm UI thread) to `sink`,
/// replacing any earlier sink. Call it at startup; until then warnings go to
/// `console.warn`.
pub fn set_warn(sink: WarnFn) {
    WARN.with(|slot| slot.set(sink));
}

fn warn(message: &str) {
    let sink = WARN.with(Cell::get);
    sink(message);
}

#[cfg(test)]
mod tests;
