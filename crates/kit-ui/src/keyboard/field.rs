//! Which focused control needs room above the keyboard, and which tap keeps a
//! focused field's keyboard up. Typed inputs and pure helpers first, then the
//! thin DOM readers that feed them.

use wasm_bindgen::JsCast;
use web_sys::{Element, Event, HtmlElement, HtmlLabelElement};

use crate::sheet::{SHEET_CLASS, TAP_SLOP_PX};

/// Below this measured inset the keyboard counts as unmeasured.
pub(crate) const MIN_IME_PX: f64 = 80.0;
/// Fallback cover as a share of the layout height, at least [`MIN_FALLBACK_PX`].
pub(crate) const FALLBACK_IME_RATIO: f64 = 0.45;
pub(crate) const MIN_FALLBACK_PX: f64 = 240.0;

const RECORD_FIELD_CLASS: &str = "record-field";
const RECORD_FORM_BUTTON: &str = ".record-form button";
/// Candidates for a first-tap-acts control inside a sheet. A `label` counts
/// only when it labels a tap control (see [`is_tap_control`]).
const SHEET_TAP_CANDIDATE: &str =
    "button, [role=\"button\"], a[href], input[type=\"checkbox\"], input[type=\"radio\"], label";

/// `(pointer: coarse)`: a touch screen, so an on-screen keyboard.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(crate) enum Pointer {
    Coarse,
    Fine,
}

/// What kind of control has focus, for the keyboard inset and reveal.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(crate) enum FocusedField {
    None,
    /// A `.record-field`.
    RecordField,
    /// A text-entry control inside `.kit-sheet`.
    SheetField,
}

impl FocusedField {
    /// Gets the fallback inset and is scrolled into view.
    pub(crate) const fn needs_room(self) -> bool {
        match self {
            Self::None => false,
            Self::RecordField | Self::SheetField => true,
        }
    }
}

/// How a control takes input.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(crate) enum EntryKind {
    /// Raises the on-screen keyboard.
    Text,
    /// Opens a native picker (`select`, `date`, `time`, ...).
    NativePicker,
    /// Checkbox or radio.
    Toggle,
    /// Anything else, including read-only fields.
    NotEntry,
}

/// `tag` is lower-case; `input_type` is the raw `type` attribute.
pub(crate) fn entry_kind(
    tag: &str,
    input_type: Option<&str>,
    read_only: bool,
    content_editable: bool,
) -> EntryKind {
    match tag {
        _ if content_editable => EntryKind::Text,
        "textarea" if read_only => EntryKind::NotEntry,
        "textarea" => EntryKind::Text,
        "select" => EntryKind::NativePicker,
        "input" => {
            let kind = input_type.map(str::to_ascii_lowercase).unwrap_or_default();
            match kind.as_str() {
                "checkbox" | "radio" => EntryKind::Toggle,
                "date" | "time" | "datetime-local" | "month" | "week" | "color" | "file" => {
                    EntryKind::NativePicker
                }
                "button" | "submit" | "reset" | "image" | "hidden" | "range" => EntryKind::NotEntry,
                // Missing, text-like or unknown types are text inputs.
                _ if read_only => EntryKind::NotEntry,
                _ => EntryKind::Text,
            }
        }
        _ => EntryKind::NotEntry,
    }
}

pub(crate) const fn focused_field(
    record_field: bool,
    entry: EntryKind,
    in_sheet: bool,
) -> FocusedField {
    match (record_field, entry, in_sheet) {
        (true, _, _) => FocusedField::RecordField,
        (false, EntryKind::Text, true) => FocusedField::SheetField,
        _ => FocusedField::None,
    }
}

/// Keyboard cover in px: 0 on a fine pointer; the fallback estimate while a
/// field that needs room is focused and the measured inset is under
/// [`MIN_IME_PX`]; otherwise the measured inset.
pub(crate) fn ime_cover_px(
    pointer: Pointer,
    field: FocusedField,
    measured: f64,
    layout_h: f64,
) -> f64 {
    match pointer {
        Pointer::Fine => 0.0,
        Pointer::Coarse if field.needs_room() && measured < MIN_IME_PX => {
            (layout_h * FALLBACK_IME_RATIO).max(MIN_FALLBACK_PX)
        }
        Pointer::Coarse => measured.max(0.0),
    }
}

/// A control whose tap keeps the focused field (and the keyboard).
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(crate) enum KeepTarget {
    /// `.record-form button` (unchanged: clicks on release over the same button).
    RecordFormButton,
    /// A tap control inside `.kit-sheet` (clicks only under [`TAP_SLOP_PX`]).
    SheetControl,
}

pub(crate) fn should_click(target: KeepTarget, moved_px: f64) -> bool {
    match target {
        KeepTarget::RecordFormButton => true,
        KeepTarget::SheetControl => moved_px < TAP_SLOP_PX,
    }
}

/// Button, `role="button"`, link with `href`, checkbox or radio. Text entry
/// and native pickers never count.
pub(crate) fn is_tap_control(
    tag: &str,
    input_type: Option<&str>,
    role: Option<&str>,
    has_href: bool,
) -> bool {
    match tag {
        "button" => true,
        "a" if has_href => true,
        "input" => input_type.is_some_and(|kind| {
            kind.eq_ignore_ascii_case("checkbox") || kind.eq_ignore_ascii_case("radio")
        }),
        _ => role == Some("button"),
    }
}

/// The focused control's [`FocusedField`].
pub(crate) fn current_field() -> FocusedField {
    let Some(el) = web_sys::window()
        .and_then(|window| window.document())
        .and_then(|doc| doc.active_element())
        .and_then(|el| el.dyn_into::<HtmlElement>().ok())
    else {
        return FocusedField::None;
    };
    let record_field = el
        .class_name()
        .split_whitespace()
        .any(|class| class == RECORD_FIELD_CLASS);
    let in_sheet = in_sheet(&el);
    focused_field(record_field, element_entry_kind(&el), in_sheet)
}

fn in_sheet(el: &Element) -> bool {
    el.closest(&format!(".{SHEET_CLASS}"))
        .is_ok_and(|sheet| sheet.is_some())
}

fn lower_tag(el: &Element) -> String {
    el.tag_name().to_ascii_lowercase()
}

fn element_entry_kind(el: &HtmlElement) -> EntryKind {
    entry_kind(
        &lower_tag(el),
        el.get_attribute("type").as_deref(),
        el.has_attribute("readonly"),
        el.is_content_editable(),
    )
}

fn element_is_tap_control(el: &Element) -> bool {
    is_tap_control(
        &lower_tag(el),
        el.get_attribute("type").as_deref(),
        el.get_attribute("role").as_deref(),
        el.has_attribute("href"),
    )
}

/// The enabled control under `event` whose tap keeps the focused field, if any.
pub(crate) fn keep_target(event: &Event) -> Option<(HtmlElement, KeepTarget)> {
    let target = event.target()?;
    let el = target.dyn_ref::<Element>().cloned().or_else(|| {
        target
            .dyn_ref::<web_sys::Node>()
            .and_then(|node| node.parent_element())
    })?;
    if let Some(button) = el.closest(RECORD_FORM_BUTTON).ok().flatten() {
        if button.has_attribute("disabled") {
            return None;
        }
        return Some((button.dyn_into().ok()?, KeepTarget::RecordFormButton));
    }
    let control = el.closest(SHEET_TAP_CANDIDATE).ok().flatten()?;
    if !in_sheet(&control) || control.has_attribute("disabled") {
        return None;
    }
    if let Some(label) = control.dyn_ref::<HtmlLabelElement>() {
        let labelled = label.control()?;
        if !element_is_tap_control(&labelled) || labelled.has_attribute("disabled") {
            return None;
        }
    }
    Some((control.dyn_into().ok()?, KeepTarget::SheetControl))
}
