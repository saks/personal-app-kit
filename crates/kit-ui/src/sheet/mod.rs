//! [`Sheet`]: the kit's one markup component (the named exception to "no
//! markup components"). It owns behaviour, not the look: structure, ARIA and
//! behaviour classes. Colours, radii, padding, width and the header, body and
//! footer content come from the app.
//!
//! Structure (fixed child order):
//!
//! ```text
//! .modal.kit-sheet[data-testid][role][aria-*]
//!   .modal-box.kit-sheet-panel[tabindex=-1]   (+ panel_class, height variables)
//!     .kit-sheet-handle > .kit-sheet-handle-pill  only Bottom { swipe: Swipe::Dismiss }
//!     .kit-sheet-head > header (as passed)        only Bottom { swipe: Swipe::Dismiss }
//!     header (as passed)                          otherwise (the v0.2.5 DOM)
//!     .kit-sheet-body                          scrolls
//!     .kit-sheet-foot                          only with a footer; nav/keyboard padding
//!   .modal-backdrop[aria-hidden]               the whole scrim: --kit-sheet-backdrop
//! ```
//!
//! Swipe-down (opt-in, `Bottom { swipe: Swipe::Dismiss }` only): a downward
//! drag on the handle, the header, or the body at its top follows the finger
//! and dismisses with [`DismissReason::Swipe`] past 30% of the panel height or
//! on a fling; otherwise it snaps back. See `gesture` for the thresholds.
//!
//! Behaviour (with `css/sheet.css`, which each app inlines through its
//! `scripts/kit-css.sh`):
//! - Keyboard lift: the sheet pads by `--ime-bottom` and the panel is capped
//!   above the keyboard; the body scrolls. Read from the sheet's own subtree,
//!   so an e2e can set `--ime-bottom` on `.modal.kit-sheet`.
//! - Focus: [`InitialFocus`] on open, [`ReturnFocus`] on close, Tab trapped.
//! - Background `inert`, `<html>` scroll locked; nested sheets stack and only
//!   the topmost handles keys and Android Back.
//! - Dismissal: [`on_dismiss`](SheetProps::on_dismiss) with a [`DismissReason`]
//!   after the exit animation. The app unmounts the sheet; it never removes
//!   itself. While the keyboard is up, a backdrop tap or an Escape only blurs
//!   the focused field. The app's own ✕ / Cancel asks through a
//!   [`SheetHandle`] with [`DismissReason::CloseButton`], so it animates too.
//! - Scrim: the backdrop paints the whole scrim from `--kit-sheet-backdrop`
//!   (default `oklch(0% 0 0 / 0.4)`, daisyUI's look); `.kit-sheet` itself is
//!   transparent.

use std::cell::Cell;

use yew::prelude::*;

use crate::overlay::{OverlayClose, portal_into, use_overlay_host, use_overlay_keys};

mod background;
mod dismiss;
mod drag;
mod focus;
mod gesture;
mod handle;
mod height;
mod view;

pub use dismiss::{DismissReason, SheetEscape};
pub use focus::{InitialFocus, ReturnFocus};
pub use handle::{SheetHandle, use_sheet_handle};
pub use height::{Percent, PercentError, SheetHeight};

pub(crate) use dismiss::TAP_SLOP_PX;
use dismiss::{Dismisser, Phase};
use view::{backdrop_handlers, view};

/// Class on every sheet's outer `.modal`, for docs and app e2e selectors.
pub const SHEET_CLASS: &str = "kit-sheet";

/// Whether a `Bottom` sheet can be swiped down to close.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum Swipe {
    /// No handle, no drag. The default until phase 3's unsaved-input guard.
    #[default]
    Off,
    /// Swipe-down on the handle, the header or (at its top) the body closes
    /// the sheet with [`DismissReason::Swipe`].
    Dismiss,
}

/// Placement and what the sheet announces. The default is
/// `Bottom { swipe: Swipe::Off }`.
#[derive(Clone, PartialEq, Debug)]
pub enum SheetVariant {
    /// Bottom sheet, `role="dialog"`; a backdrop tap dismisses. `swipe` is
    /// opt-in ([`Swipe::Dismiss`]); the default is [`Swipe::Off`].
    Bottom {
        /// Whether swipe-down closes the sheet.
        swipe: Swipe,
    },
    /// Centred confirm, `role="alertdialog"`. `described_by` is the id of the
    /// consequence text. The backdrop is inert.
    Alert {
        /// Id set on `aria-describedby`.
        described_by: AttrValue,
    },
}

impl Default for SheetVariant {
    fn default() -> Self {
        Self::Bottom { swipe: Swipe::Off }
    }
}

impl SheetVariant {
    /// Classes on the outer `.modal`.
    pub const fn class(&self) -> &'static str {
        match self {
            Self::Bottom { .. } => "modal modal-open modal-bottom kit-sheet",
            Self::Alert { .. } => "modal modal-open kit-sheet kit-sheet-alert",
        }
    }

    /// ARIA role of the outer `.modal`.
    pub const fn role(&self) -> &'static str {
        match self {
            Self::Bottom { .. } => "dialog",
            Self::Alert { .. } => "alertdialog",
        }
    }

    /// A bottom sheet with swipe-down on.
    pub(crate) const fn swipe_dismiss(&self) -> bool {
        matches!(
            self,
            Self::Bottom {
                swipe: Swipe::Dismiss
            }
        )
    }

    fn described_by(&self) -> Option<AttrValue> {
        match self {
            Self::Bottom { .. } => None,
            Self::Alert { described_by } => Some(described_by.clone()),
        }
    }
}

/// Props of [`Sheet`].
#[derive(Properties, PartialEq)]
pub struct SheetProps {
    /// `data-testid` on the outer `.modal`.
    pub test_id: AttrValue,
    /// Id of the app-rendered heading, set on `aria-labelledby`.
    pub labelled_by: AttrValue,
    /// The sheet asks to close, after its exit animation (every reason except
    /// `Programmatic`, unless reduced motion). The app **must** unmount the
    /// sheet here; it never closes itself. If it stays mounted, it returns to
    /// open one tick later.
    pub on_dismiss: Callback<DismissReason>,
    /// Lets app code (a ✕, Cancel, or a `SheetEscape::Custom` handler) request
    /// an animated dismissal. Optional: the sheet also provides its handle as
    /// a context to its header, body and footer.
    #[prop_or_default]
    pub handle: SheetHandle,
    #[prop_or_default]
    pub variant: SheetVariant,
    #[prop_or_default]
    pub height: SheetHeight,
    #[prop_or_default]
    pub initial_focus: InitialFocus,
    #[prop_or_default]
    pub return_focus: ReturnFocus,
    #[prop_or_default]
    pub escape: SheetEscape,
    /// The app's look on the panel: background, radius, padding, width.
    #[prop_or_default]
    pub panel_class: Classes,
    /// Pinned above the body.
    #[prop_or_default]
    pub header: Option<Html>,
    /// Pinned under the body, inside `.kit-sheet-foot` (nav bar / keyboard padding).
    #[prop_or_default]
    pub footer: Option<Html>,
    /// The scrolling body.
    pub children: Children,
}

/// Bottom sheet or centred alert. Mount it only while open; see the module docs.
#[function_component(Sheet)]
pub fn sheet(props: &SheetProps) -> Html {
    let modal_ref = use_node_ref();
    let panel_ref = use_node_ref();
    let host = use_overlay_host();
    let phase = use_memo((), |_| Cell::new(Phase::Open));
    let alive = use_memo((), |_| Cell::new(true));
    let press = use_mut_ref(|| None::<dismiss::Press>);
    let force = use_force_update();
    let dismisser = Dismisser {
        phase: phase.clone(),
        alive: alive.clone(),
        modal: modal_ref.clone(),
        variant: props.variant.clone(),
        on_dismiss: props.on_dismiss.clone(),
        rerender: Callback::from(move |()| force.force_update()),
    };
    // Re-bound every render, so the handle always uses the latest on_dismiss.
    props.handle.bind(dismisser.clone());
    use_effect_with(props.handle.clone(), |handle| {
        let handle = handle.clone();
        move || handle.unbind()
    });
    {
        let dismisser = dismisser.clone();
        let escape = props.escape.clone();
        let on_escape = Callback::from(move |()| dismisser.escape(&escape));
        use_overlay_keys(
            OverlayClose::Plain(on_escape),
            panel_ref.clone(),
            host.clone(),
        );
    }
    // Read during the first render, before a child's effect can take focus.
    let previous = use_memo((), |_| focus::active_element());
    let return_focus = use_mut_ref(ReturnFocus::default);
    *return_focus.borrow_mut() = props.return_focus.clone();
    {
        let host = host.clone();
        let panel_ref = panel_ref.clone();
        let initial_focus = props.initial_focus.clone();
        use_effect_with((), move |_| {
            let previous = (*previous).clone();
            let background = background::lock(host.as_ref());
            focus::focus_on_open(&panel_ref, &initial_focus);
            move || {
                alive.set(false);
                drop(background);
                focus::focus_on_close(&return_focus.borrow(), previous, host.as_ref());
            }
        });
    }
    let backdrop = match props.variant {
        SheetVariant::Bottom { .. } => Some(backdrop_handlers(&dismisser, &press)),
        SheetVariant::Alert { .. } => None,
    };
    drag::use_drag(&props.variant, panel_ref.clone(), dismisser.clone());
    let content = view(props, &modal_ref, &panel_ref, phase.get(), backdrop);
    portal_into(
        host,
        html! {
            <ContextProvider<SheetHandle> context={props.handle.clone()}>
                { content }
            </ContextProvider<SheetHandle>>
        },
    )
}

#[cfg(test)]
mod tests;

#[cfg(test)]
#[path = "css/tests.rs"]
mod css_tests;
