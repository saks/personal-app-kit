use super::*;

fn pct(value: u8) -> Percent {
    Percent::try_from(value).unwrap()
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
