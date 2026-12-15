use futures::executor::block_on;
use yew::LocalServerRenderer;
use yew::prelude::*;

use super::dismiss::Phase;
use super::view::{BackdropHandlers, view};
use super::{Percent, SHEET_CLASS, SheetHeight, SheetProps, SheetVariant, Swipe};

pub(super) fn alert() -> SheetVariant {
    SheetVariant::Alert {
        described_by: AttrValue::Static("confirm-body"),
    }
}

#[test]
fn variant_maps_to_class_literal_and_role() {
    assert_eq!(
        SheetVariant::default(),
        SheetVariant::Bottom { swipe: Swipe::Off }
    );
    assert_eq!(
        SheetVariant::Bottom { swipe: Swipe::Off }.class(),
        "modal modal-open modal-bottom kit-sheet"
    );
    assert_eq!(SheetVariant::Bottom { swipe: Swipe::Off }.role(), "dialog");
    assert_eq!(
        alert().class(),
        "modal modal-open kit-sheet kit-sheet-alert"
    );
    assert_eq!(alert().role(), "alertdialog");
    assert!(
        SheetVariant::Bottom { swipe: Swipe::Off }
            .class()
            .split(' ')
            .any(|c| c == SHEET_CLASS)
    );
    assert!(alert().class().split(' ').any(|c| c == SHEET_CLASS));
}

#[derive(Properties, PartialEq)]
struct HarnessProps {
    sheet: SheetProps,
    phase: Phase,
}

#[function_component(Harness)]
fn harness(props: &HarnessProps) -> Html {
    let backdrop = match props.sheet.variant {
        SheetVariant::Bottom { .. } => Some(BackdropHandlers {
            down: Callback::noop(),
            up: Callback::noop(),
            cancel: Callback::noop(),
        }),
        SheetVariant::Alert { .. } => None,
    };
    view(
        &props.sheet,
        &NodeRef::default(),
        &NodeRef::default(),
        props.phase,
        backdrop,
    )
}

pub(super) fn sheet(
    variant: SheetVariant,
    height: SheetHeight,
    footer: Option<Html>,
) -> SheetProps {
    yew::props!(SheetProps {
        test_id: "rename-item",
        labelled_by: "rename-item-title",
        on_dismiss: Callback::noop(),
        variant,
        height,
        panel_class: classes!("bg-base-200", "p-0"),
        header: Some(html! { <h2 id="rename-item-title">{ "Rename" }</h2> }),
        footer,
        children: Children::new(vec![html! { <input id="name" /> }]),
    })
}

pub(super) fn render_phase(sheet: SheetProps, phase: Phase) -> String {
    let renderer =
        LocalServerRenderer::<Harness>::with_props(HarnessProps { sheet, phase }).hydratable(false);
    block_on(renderer.render())
}

pub(super) fn render(sheet: SheetProps) -> String {
    render_phase(sheet, Phase::Open)
}

/// The opening tag that contains `needle`.
fn tag<'a>(html: &'a str, needle: &str) -> &'a str {
    let at = html
        .find(needle)
        .unwrap_or_else(|| panic!("{needle} not in {html}"));
    let start = html[..=at].rfind('<').unwrap();
    let end = at + html[at..].find('>').unwrap();
    &html[start..=end]
}

#[test]
fn bottom_markup_has_structure_aria_and_slots_in_order() {
    let html = render(sheet(
        SheetVariant::Bottom { swipe: Swipe::Off },
        SheetHeight::Auto,
        Some(html! { <button id="save">{ "Save" }</button> }),
    ));
    let modal = tag(&html, "data-testid=\"rename-item\"");
    assert!(
        modal.contains("class=\"modal modal-open modal-bottom kit-sheet\""),
        "{modal}"
    );
    assert!(modal.contains("role=\"dialog\""));
    assert!(modal.contains("aria-modal=\"true\""));
    assert!(modal.contains("aria-labelledby=\"rename-item-title\""));
    assert!(!modal.contains("aria-describedby"));
    assert!(!modal.contains("data-kit-sheet-exit"));
    let panel = tag(&html, "kit-sheet-panel");
    assert!(
        panel.contains("class=\"modal-box kit-sheet-panel bg-base-200 p-0\""),
        "{panel}"
    );
    assert!(panel.contains("tabindex=\"-1\""));
    assert!(!panel.contains("style="));
    let order = [
        "kit-sheet-panel",
        "id=\"rename-item-title\"",
        "class=\"kit-sheet-body\"",
        "id=\"name\"",
        "class=\"kit-sheet-foot\"",
        "id=\"save\"",
        "class=\"modal-backdrop\"",
    ];
    let positions: Vec<usize> = order
        .iter()
        .map(|needle| html.find(needle).unwrap())
        .collect();
    assert!(positions.windows(2).all(|pair| pair[0] < pair[1]), "{html}");
    assert!(tag(&html, "modal-backdrop").contains("aria-hidden=\"true\""));
    assert!(!html.contains("<button class=\"modal-backdrop"));
}

#[test]
fn no_footer_renders_no_foot() {
    let html = render(sheet(
        SheetVariant::Bottom { swipe: Swipe::Off },
        SheetHeight::Auto,
        None,
    ));
    assert!(!html.contains("kit-sheet-foot"), "{html}");
    assert!(html.contains("class=\"kit-sheet-body\""));
}

#[test]
fn alert_markup_announces_and_describes() {
    let html = render(sheet(alert(), SheetHeight::Auto, None));
    let modal = tag(&html, "data-testid=\"rename-item\"");
    assert!(
        modal.contains("class=\"modal modal-open kit-sheet kit-sheet-alert\""),
        "{modal}"
    );
    assert!(modal.contains("role=\"alertdialog\""));
    assert!(modal.contains("aria-describedby=\"confirm-body\""));
    assert!(tag(&html, "modal-backdrop").contains("aria-hidden=\"true\""));
}

#[test]
fn height_variables_are_inline_on_the_panel() {
    let html = render(sheet(
        SheetVariant::Bottom { swipe: Swipe::Off },
        SheetHeight::Fixed(Percent::new::<80>()),
        None,
    ));
    let panel = tag(&html, "kit-sheet-panel");
    assert!(
        panel.contains("style=\"--kit-sheet-max: 80dvh; --kit-sheet-h: 80dvh;\""),
        "{panel}"
    );
}

#[test]
fn exiting_sheet_is_marked_for_the_exit_animation() {
    let html = render_phase(
        sheet(
            SheetVariant::Bottom { swipe: Swipe::Off },
            SheetHeight::Auto,
            None,
        ),
        Phase::Exiting,
    );
    assert!(
        tag(&html, "data-testid=\"rename-item\"").contains("data-kit-sheet-exit"),
        "{html}"
    );
}

#[test]
fn backdrop_markup_is_the_styled_element() {
    for variant in [SheetVariant::Bottom { swipe: Swipe::Off }, alert()] {
        let html = render(sheet(variant, SheetHeight::Auto, None));
        let backdrop = tag(&html, "modal-backdrop");
        assert!(backdrop.contains("class=\"modal-backdrop\""), "{backdrop}");
        assert!(
            html.find("kit-sheet-panel").unwrap() < html.find("modal-backdrop").unwrap(),
            "{html}"
        );
    }
}
