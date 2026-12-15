use super::{HoldEdge, InertLedger, ReleaseEdge};

const PAGE: u32 = 1;
const HOST_A: u32 = 2;

#[test]
fn lower_sheet_closing_first_keeps_the_page_inert_under_the_upper_one() {
    let mut ledger = InertLedger::new();
    // Sheet A opens over the page.
    assert_eq!(ledger.hold(PAGE, false), HoldEdge::SetInert);
    // Sheet B opens over A: the page is already held, A's host is new.
    assert_eq!(ledger.hold(PAGE, true), HoldEdge::Held);
    assert_eq!(ledger.hold(HOST_A, false), HoldEdge::SetInert);
    // A unmounts first (out of order): the page stays inert for B.
    assert_eq!(ledger.release(&PAGE), ReleaseEdge::Held);
    // B unmounts: now the page comes back.
    assert_eq!(ledger.release(&PAGE), ReleaseEdge::ClearInert);
    assert_eq!(ledger.release(&HOST_A), ReleaseEdge::ClearInert);
    assert_eq!(ledger.release(&PAGE), ReleaseEdge::NotHeld);
}

#[test]
fn in_order_close_releases_each_element_once() {
    let mut ledger = InertLedger::new();
    assert_eq!(ledger.hold(PAGE, false), HoldEdge::SetInert);
    assert_eq!(ledger.hold(PAGE, true), HoldEdge::Held);
    assert_eq!(ledger.hold(HOST_A, false), HoldEdge::SetInert);
    // B closes first.
    assert_eq!(ledger.release(&PAGE), ReleaseEdge::Held);
    assert_eq!(ledger.release(&HOST_A), ReleaseEdge::ClearInert);
    // Then A.
    assert_eq!(ledger.release(&PAGE), ReleaseEdge::ClearInert);
}

#[test]
fn app_set_inert_is_never_counted_or_removed() {
    let mut ledger = InertLedger::new();
    assert_eq!(ledger.hold(PAGE, true), HoldEdge::AppOwned);
    assert_eq!(ledger.release(&PAGE), ReleaseEdge::NotHeld);
}
