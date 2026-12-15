use futures::executor::block_on;
use yew::LocalServerRenderer;
use yew::prelude::*;

use super::background::{LockEdge, ScrollLock};
use super::dismiss::{
    BackdropDown, EscapeOutcome, Exit, Keyboard, Motion, Phase, Press, backdrop_down,
    escape_outcome, exit_for, is_backdrop_tap, keyboard_from_inset,
};
use super::{
    BackdropHandlers, DismissReason, Percent, PercentError, SHEET_CLASS, SheetEscape, SheetHeight,
    SheetProps, SheetVariant, view,
};

fn pct(value: u8) -> Percent {
    Percent::try_from(value).unwrap()
}

fn alert() -> SheetVariant {
    SheetVariant::Alert {
        described_by: AttrValue::Static("confirm-body"),
    }
}

#[test]
fn percent_new_checks_literals_at_compile_time() {
    assert_eq!(Percent::new::<1>().get(), 1);
    assert_eq!(Percent::new::<85>(), pct(85));
    assert_eq!(Percent::new::<100>().get(), 100);
}

#[test]
fn percent_accepts_1_to_100_only() {
    assert_eq!(Percent::try_from(0), Err(PercentError::Zero));
    assert_eq!(pct(1).get(), 1);
    assert_eq!(pct(100).get(), 100);
    assert_eq!(Percent::try_from(101), Err(PercentError::TooLarge(101)));
    assert_eq!(Percent::try_from(255), Err(PercentError::TooLarge(255)));
    assert!(!PercentError::Zero.to_string().is_empty());
}

#[test]
fn height_reaches_css_only_through_inline_variables() {
    assert_eq!(SheetHeight::default(), SheetHeight::Auto);
    assert_eq!(SheetHeight::Auto.style(), None);
    assert_eq!(
        SheetHeight::Max(pct(80)).style().as_deref(),
        Some("--kit-sheet-max: 80dvh;")
    );
    assert_eq!(
        SheetHeight::Fixed(pct(85)).style().as_deref(),
        Some("--kit-sheet-max: 85dvh; --kit-sheet-h: 85dvh;")
    );
}

#[test]
fn variant_maps_to_class_literal_and_role() {
    assert_eq!(SheetVariant::default(), SheetVariant::Bottom);
    assert_eq!(
        SheetVariant::Bottom.class(),
        "modal modal-open modal-bottom kit-sheet"
    );
    assert_eq!(SheetVariant::Bottom.role(), "dialog");
    assert_eq!(
        alert().class(),
        "modal modal-open kit-sheet kit-sheet-alert"
    );
    assert_eq!(alert().role(), "alertdialog");
    assert!(
        SheetVariant::Bottom
            .class()
            .split(' ')
            .any(|c| c == SHEET_CLASS)
    );
    assert!(alert().class().split(' ').any(|c| c == SHEET_CLASS));
}

#[test]
fn escape_blurs_first_while_the_keyboard_is_up() {
    let custom = Callback::from(|()| ());
    for escape in [SheetEscape::Dismiss, SheetEscape::Custom(custom.clone())] {
        assert_eq!(
            escape_outcome(Phase::Open, Keyboard::Up, &escape),
            EscapeOutcome::BlurField
        );
        assert_eq!(
            escape_outcome(Phase::Exiting, Keyboard::Down, &escape),
            EscapeOutcome::Ignore
        );
        assert_eq!(
            escape_outcome(Phase::Exiting, Keyboard::Up, &escape),
            EscapeOutcome::Ignore
        );
    }
    assert_eq!(
        escape_outcome(Phase::Open, Keyboard::Down, &SheetEscape::Dismiss),
        EscapeOutcome::Dismiss
    );
    assert_eq!(
        escape_outcome(
            Phase::Open,
            Keyboard::Down,
            &SheetEscape::Custom(custom.clone())
        ),
        EscapeOutcome::Custom(custom)
    );
}

#[test]
fn backdrop_press_with_keyboard_up_only_blurs() {
    assert_eq!(backdrop_down(Keyboard::Up), BackdropDown::BlurField);
    assert_eq!(backdrop_down(Keyboard::Down), BackdropDown::Track);
}

#[test]
fn backdrop_tap_needs_same_pointer_and_under_8px() {
    let press = Some(Press {
        pointer_id: 3,
        x: 100.0,
        y: 200.0,
    });
    assert!(is_backdrop_tap(press, 3, 100.0, 200.0));
    assert!(is_backdrop_tap(press, 3, 105.0, 205.0));
    assert!(!is_backdrop_tap(press, 3, 108.0, 200.0));
    assert!(!is_backdrop_tap(press, 3, 100.0, 192.0));
    assert!(!is_backdrop_tap(press, 4, 100.0, 200.0));
    // Pressed in the panel (nothing tracked), released on the backdrop.
    assert!(!is_backdrop_tap(None, 3, 100.0, 200.0));
}

#[test]
fn exit_runs_before_dismiss_unless_reduced_or_programmatic() {
    let bottom = SheetVariant::Bottom;
    for reason in [DismissReason::Backdrop, DismissReason::Escape] {
        assert_eq!(exit_for(&bottom, reason, Motion::Full), Exit::AfterMs(180));
        assert_eq!(exit_for(&alert(), reason, Motion::Full), Exit::AfterMs(120));
        assert_eq!(exit_for(&bottom, reason, Motion::Reduced), Exit::Now);
        assert_eq!(exit_for(&alert(), reason, Motion::Reduced), Exit::Now);
    }
    assert_eq!(
        exit_for(&bottom, DismissReason::Programmatic, Motion::Full),
        Exit::Now
    );
}

#[test]
fn keyboard_is_up_only_for_a_positive_inset() {
    assert_eq!(keyboard_from_inset("340px"), Keyboard::Up);
    assert_eq!(keyboard_from_inset(" 0.5px "), Keyboard::Up);
    assert_eq!(keyboard_from_inset("0px"), Keyboard::Down);
    assert_eq!(keyboard_from_inset(""), Keyboard::Down);
    assert_eq!(keyboard_from_inset("calc(1px)"), Keyboard::Down);
}

#[test]
fn scroll_lock_locks_on_first_and_unlocks_on_last() {
    let mut lock = ScrollLock::new();
    assert_eq!(lock.release(), LockEdge::Hold);
    assert_eq!(lock.acquire(), LockEdge::Lock);
    assert_eq!(lock.acquire(), LockEdge::Hold);
    assert_eq!(lock.release(), LockEdge::Hold);
    assert_eq!(lock.release(), LockEdge::Unlock);
    assert_eq!(lock.release(), LockEdge::Hold);
}

#[derive(Properties, PartialEq)]
struct HarnessProps {
    sheet: SheetProps,
    phase: Phase,
}

#[function_component(Harness)]
fn harness(props: &HarnessProps) -> Html {
    let backdrop = match props.sheet.variant {
        SheetVariant::Bottom => Some(BackdropHandlers {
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

fn sheet(variant: SheetVariant, height: SheetHeight, footer: Option<Html>) -> SheetProps {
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

fn render_phase(sheet: SheetProps, phase: Phase) -> String {
    let renderer =
        LocalServerRenderer::<Harness>::with_props(HarnessProps { sheet, phase }).hydratable(false);
    block_on(renderer.render())
}

fn render(sheet: SheetProps) -> String {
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
        SheetVariant::Bottom,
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
    let html = render(sheet(SheetVariant::Bottom, SheetHeight::Auto, None));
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
        SheetVariant::Bottom,
        SheetHeight::Fixed(pct(80)),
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
        sheet(SheetVariant::Bottom, SheetHeight::Auto, None),
        Phase::Exiting,
    );
    assert!(
        tag(&html, "data-testid=\"rename-item\"").contains("data-kit-sheet-exit"),
        "{html}"
    );
}

const SHEET_CSS: &str = include_str!("../../css/sheet.css");

/// The declaration block of the first rule whose selector list is exactly `selector`.
fn css_rule<'a>(selector: &str) -> &'a str {
    let open = format!("\n{selector} {{\n");
    let start = SHEET_CSS
        .find(&open)
        .unwrap_or_else(|| panic!("no rule {selector}"))
        + open.len();
    let end = start + SHEET_CSS[start..].find('}').unwrap();
    &SHEET_CSS[start..end]
}

#[test]
fn backdrop_reads_the_documented_scrim_property_defaulting_to_v0_2_4() {
    let rule = css_rule(".kit-sheet > .modal-backdrop");
    assert!(
        rule.contains("background-color: var(--kit-sheet-backdrop, transparent);"),
        "{rule}"
    );
    assert!(
        rule.contains("position: fixed;") && rule.contains("inset: 0;"),
        "{rule}"
    );
    // The kit only reads the property, so a value on :root/html or on
    // .kit-sheet both reach the backdrop.
    assert!(!SHEET_CSS.contains("--kit-sheet-backdrop:"));
}

#[test]
fn backdrop_fade_stays_instant_under_reduced_motion() {
    let reduced = &SHEET_CSS[SHEET_CSS
        .find("@media (prefers-reduced-motion: reduce)")
        .unwrap()..];
    let block = &reduced[..reduced.find("animation: none;").unwrap()];
    assert!(block.contains(".kit-sheet > .modal-backdrop,"), "{block}");
    assert!(
        block.contains(".kit-sheet[data-kit-sheet-exit] > .modal-backdrop,"),
        "{block}"
    );
}

#[test]
fn backdrop_markup_is_the_styled_element() {
    for variant in [SheetVariant::Bottom, alert()] {
        let html = render(sheet(variant, SheetHeight::Auto, None));
        let backdrop = tag(&html, "modal-backdrop");
        assert!(backdrop.contains("class=\"modal-backdrop\""), "{backdrop}");
        assert!(
            html.find("kit-sheet-panel").unwrap() < html.find("modal-backdrop").unwrap(),
            "{html}"
        );
    }
}
