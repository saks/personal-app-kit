const BOTTOM_FOOT: &str = r#"<div role="dialog" aria-modal="true" aria-labelledby="rename-item-title" data-testid="rename-item" class="modal modal-open modal-bottom kit-sheet"><div tabindex="-1" class="modal-box kit-sheet-panel bg-base-200 p-0"><h2 id="rename-item-title">Rename</h2><div class="kit-sheet-body"><input id="name"></div><div class="kit-sheet-foot"><button id="save">Save</button></div></div><div aria-hidden="true" class="modal-backdrop"></div></div>"#;
const BOTTOM_NOFOOT: &str = r#"<div role="dialog" aria-modal="true" aria-labelledby="rename-item-title" data-testid="rename-item" class="modal modal-open modal-bottom kit-sheet"><div tabindex="-1" class="modal-box kit-sheet-panel bg-base-200 p-0"><h2 id="rename-item-title">Rename</h2><div class="kit-sheet-body"><input id="name"></div></div><div aria-hidden="true" class="modal-backdrop"></div></div>"#;
const ALERT_FOOT: &str = r#"<div role="alertdialog" aria-modal="true" aria-labelledby="rename-item-title" aria-describedby="confirm-body" data-testid="rename-item" class="modal modal-open kit-sheet kit-sheet-alert"><div tabindex="-1" class="modal-box kit-sheet-panel bg-base-200 p-0"><h2 id="rename-item-title">Rename</h2><div class="kit-sheet-body"><input id="name"></div><div class="kit-sheet-foot"><button id="save">Save</button></div></div><div aria-hidden="true" class="modal-backdrop"></div></div>"#;
const ALERT_NOFOOT: &str = r#"<div role="alertdialog" aria-modal="true" aria-labelledby="rename-item-title" aria-describedby="confirm-body" data-testid="rename-item" class="modal modal-open kit-sheet kit-sheet-alert"><div tabindex="-1" class="modal-box kit-sheet-panel bg-base-200 p-0"><h2 id="rename-item-title">Rename</h2><div class="kit-sheet-body"><input id="name"></div></div><div aria-hidden="true" class="modal-backdrop"></div></div>"#;
const BOTTOM_EXIT: &str = r#"<div role="dialog" aria-modal="true" aria-labelledby="rename-item-title" data-testid="rename-item" data-kit-sheet-exit="" class="modal modal-open modal-bottom kit-sheet"><div tabindex="-1" class="modal-box kit-sheet-panel bg-base-200 p-0"><h2 id="rename-item-title">Rename</h2><div class="kit-sheet-body"><input id="name"></div></div><div aria-hidden="true" class="modal-backdrop"></div></div>"#;

use yew::prelude::*;

use super::super::dismiss::Phase;
use super::super::tests::{alert, render, render_phase, sheet};
use super::super::{SheetHeight, SheetVariant, Swipe};

fn save() -> Option<Html> {
    Some(html! { <button id="save">{ "Save" }</button> })
}

/// Swipe off and `Alert` render exactly the v0.2.5 DOM (captured from 4125085).
#[test]
fn swipe_off_and_alert_markup_is_byte_for_byte_v0_2_5() {
    let off = SheetVariant::Bottom { swipe: Swipe::Off };
    assert_eq!(SheetVariant::default(), off);
    assert_eq!(
        render(sheet(off.clone(), SheetHeight::Auto, save())),
        BOTTOM_FOOT
    );
    assert_eq!(
        render(sheet(off.clone(), SheetHeight::Auto, None)),
        BOTTOM_NOFOOT
    );
    assert_eq!(
        render(sheet(alert(), SheetHeight::Auto, save())),
        ALERT_FOOT
    );
    assert_eq!(
        render(sheet(alert(), SheetHeight::Auto, None)),
        ALERT_NOFOOT
    );
    assert_eq!(
        render_phase(sheet(off, SheetHeight::Auto, None), Phase::Exiting),
        BOTTOM_EXIT
    );
}

/// Swipe on adds the handle, then wraps the header in `.kit-sheet-head`.
#[test]
fn swipe_dismiss_adds_the_handle_and_head_wrapper_only() {
    let on = SheetVariant::Bottom {
        swipe: Swipe::Dismiss,
    };
    let html = render(sheet(on.clone(), SheetHeight::Auto, save()));
    let expected = BOTTOM_FOOT.replace(
        r#"<h2 id="rename-item-title">Rename</h2>"#,
        concat!(
            r#"<div aria-hidden="true" class="kit-sheet-handle">"#,
            r#"<span class="kit-sheet-handle-pill bg-base-content/30"></span></div>"#,
            r#"<div class="kit-sheet-head"><h2 id="rename-item-title">Rename</h2></div>"#
        ),
    );
    assert_eq!(html, expected);
    assert_eq!(
        on.class(),
        SheetVariant::Bottom { swipe: Swipe::Off }.class()
    );
    assert_eq!(on.role(), "dialog");
    let mut no_header = sheet(on, SheetHeight::Auto, None);
    no_header.header = None;
    let html = render(no_header);
    assert!(
        html.contains(r#"<div aria-hidden="true" class="kit-sheet-handle">"#),
        "{html}"
    );
    assert!(
        html.contains(r#"<div class="kit-sheet-head"></div>"#),
        "{html}"
    );
}
