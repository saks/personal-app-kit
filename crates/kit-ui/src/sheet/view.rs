//! The sheet's markup (pure, so host tests render it with yew SSR) and the
//! backdrop pointer handlers of a `Bottom` sheet.

use std::cell::RefCell;
use std::rc::Rc;

use web_sys::PointerEvent;
use yew::prelude::*;

use super::SheetProps;
use super::dismiss::{
    BackdropDown, DismissReason, Dismisser, Phase, Press, backdrop_down, blur_active,
    is_backdrop_tap,
};

/// Backdrop pointer handlers for a `Bottom` sheet.
pub(crate) struct BackdropHandlers {
    pub(crate) down: Callback<PointerEvent>,
    pub(crate) up: Callback<PointerEvent>,
    pub(crate) cancel: Callback<PointerEvent>,
}

pub(crate) fn backdrop_handlers(
    dismisser: &Dismisser,
    press: &Rc<RefCell<Option<Press>>>,
) -> BackdropHandlers {
    let down = {
        let dismisser = dismisser.clone();
        let press = press.clone();
        Callback::from(move |event: PointerEvent| {
            *press.borrow_mut() = None;
            if dismisser.phase.get() == Phase::Exiting {
                return;
            }
            match backdrop_down(dismisser.keyboard()) {
                BackdropDown::BlurField => blur_active(),
                BackdropDown::Track => {
                    *press.borrow_mut() = Some(Press {
                        pointer_id: event.pointer_id(),
                        x: f64::from(event.client_x()),
                        y: f64::from(event.client_y()),
                    });
                }
            }
        })
    };
    let up = {
        let dismisser = dismisser.clone();
        let press = press.clone();
        Callback::from(move |event: PointerEvent| {
            let tracked = press.borrow_mut().take();
            let (x, y) = (f64::from(event.client_x()), f64::from(event.client_y()));
            if is_backdrop_tap(tracked, event.pointer_id(), x, y) {
                dismisser.request(DismissReason::Backdrop);
            }
        })
    };
    let cancel = {
        let press = press.clone();
        Callback::from(move |_: PointerEvent| *press.borrow_mut() = None)
    };
    BackdropHandlers { down, up, cancel }
}

/// The sheet's markup. Pure, so host tests render it with yew SSR.
pub(crate) fn view(
    props: &SheetProps,
    modal_ref: &NodeRef,
    panel_ref: &NodeRef,
    phase: Phase,
    backdrop: Option<BackdropHandlers>,
) -> Html {
    let exiting = match phase {
        Phase::Open => None,
        Phase::Exiting => Some(AttrValue::Static("")),
    };
    let backdrop = match backdrop {
        Some(BackdropHandlers { down, up, cancel }) => html! {
            <div
                class="modal-backdrop"
                aria-hidden="true"
                onpointerdown={down}
                onpointerup={up}
                onpointercancel={cancel}
            ></div>
        },
        None => html! { <div class="modal-backdrop" aria-hidden="true"></div> },
    };
    html! {
        <div
            ref={modal_ref.clone()}
            class={props.variant.class()}
            role={props.variant.role()}
            aria-modal="true"
            aria-labelledby={props.labelled_by.clone()}
            aria-describedby={props.variant.described_by()}
            data-testid={props.test_id.clone()}
            data-kit-sheet-exit={exiting}
        >
            <div
                ref={panel_ref.clone()}
                class={classes!("modal-box", "kit-sheet-panel", props.panel_class.clone())}
                tabindex="-1"
                style={props.height.style()}
            >
                if props.variant.swipe_dismiss() {
                    <div class="kit-sheet-handle" aria-hidden="true">
                        <span class="kit-sheet-handle-pill bg-base-content/30"></span>
                    </div>
                    <div class="kit-sheet-head">{ props.header.clone().unwrap_or_default() }</div>
                } else {
                    { props.header.clone().unwrap_or_default() }
                }
                <div class="kit-sheet-body">{ for props.children.iter() }</div>
                if let Some(footer) = props.footer.clone() {
                    <div class="kit-sheet-foot">{ footer }</div>
                }
            </div>
            { backdrop }
        </div>
    }
}

#[cfg(test)]
mod tests;
