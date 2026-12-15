//! [`SheetHandle`]: lets app code (a ✕, Cancel, or a `SheetEscape::Custom`
//! handler) ask its sheet to close through the one dismissal path.

use std::cell::RefCell;
use std::rc::Rc;

use super::dismiss::{DismissReason, Dismisser};
use yew::prelude::*;

/// Lets app code ask its sheet to close through the same path as the backdrop
/// and Escape. Create it with [`use_sheet_handle`] and pass it as
/// [`SheetProps::handle`](super::SheetProps::handle), or read it inside the
/// sheet's header, body or footer with `use_context::<SheetHandle>()`.
///
/// ```no_run
/// use kit_ui::sheet::{DismissReason, Sheet, SheetHandle, SheetProps, use_sheet_handle};
/// use yew::prelude::*;
///
/// #[function_component(CloseButton)]
/// fn close_button() -> Html {
///     let handle = use_context::<SheetHandle>().expect("inside a Sheet");
///     let close = Callback::from(move |_: MouseEvent| {
///         handle.request_dismiss(DismissReason::CloseButton);
///     });
///     html! { <button onclick={close}>{ "Close" }</button> }
/// }
///
/// #[function_component(Example)]
/// fn example() -> Html {
///     let handle = use_sheet_handle();
///     html! {
///         <Sheet test_id="example" labelled_by="example-title"
///             on_dismiss={Callback::noop()} handle={handle}>
///             <CloseButton />
///         </Sheet>
///     }
/// }
/// ```
#[derive(Clone, Default)]
pub struct SheetHandle(Rc<RefCell<Option<Dismisser>>>);

impl PartialEq for SheetHandle {
    fn eq(&self, other: &Self) -> bool {
        Rc::ptr_eq(&self.0, &other.0)
    }
}

impl SheetHandle {
    /// Plays the exit (none under reduced motion or for
    /// [`DismissReason::Programmatic`]), then emits the sheet's `on_dismiss`
    /// with `reason`. A no-op when no sheet is bound or an exit is running.
    pub fn request_dismiss(&self, reason: DismissReason) {
        if let Some(dismisser) = self.bound() {
            dismisser.request(reason);
        }
    }

    /// The sheet's current dismisser, cloned so no borrow is held while it runs.
    pub(crate) fn bound(&self) -> Option<Dismisser> {
        self.0.try_borrow().ok().and_then(|slot| slot.clone())
    }

    pub(crate) fn bind(&self, dismisser: Dismisser) {
        if let Ok(mut slot) = self.0.try_borrow_mut() {
            *slot = Some(dismisser);
        }
    }

    pub(crate) fn unbind(&self) {
        if let Ok(mut slot) = self.0.try_borrow_mut() {
            *slot = None;
        }
    }
}

/// A [`SheetHandle`] owned by the calling component, stable across renders.
#[hook]
pub fn use_sheet_handle() -> SheetHandle {
    (*use_memo((), |_| SheetHandle::default())).clone()
}

#[cfg(test)]
mod tests;
