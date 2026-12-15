//! The sheet's props and variants: [`SheetProps`], [`SheetVariant`], [`Swipe`].

use yew::prelude::*;

use super::dismiss::{DismissReason, SheetEscape};
use super::focus::{InitialFocus, ReturnFocus};
use super::guard::Edits;
use super::handle::SheetHandle;
use super::height::SheetHeight;

/// Whether a `Bottom` sheet can be swiped down to close.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum Swipe {
    /// No handle, no drag. The default.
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

    pub(crate) fn described_by(&self) -> Option<AttrValue> {
        match self {
            Self::Bottom { .. } => None,
            Self::Alert { described_by } => Some(described_by.clone()),
        }
    }
}

/// Props of [`Sheet`](super::Sheet).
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
    /// Whether the sheet holds input the user would lose. With
    /// [`Edits::Unsaved`], a guarded dismissal (backdrop, Escape / Android
    /// Back, swipe, ✕ / Cancel) asks the app instead of closing; `Programmatic`
    /// never asks. Default [`Edits::Clean`].
    #[prop_or_default]
    pub edits: Edits,
    /// The scrolling body.
    pub children: Children,
}
