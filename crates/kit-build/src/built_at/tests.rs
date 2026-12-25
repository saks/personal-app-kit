use super::format_utc_minute;

#[test]
fn unix_epoch_and_the_next_minute() {
    assert_eq!(format_utc_minute(0), "1970-01-01 00:00 UTC");
    assert_eq!(format_utc_minute(59), "1970-01-01 00:00 UTC");
    assert_eq!(format_utc_minute(60), "1970-01-01 00:01 UTC");
}

#[test]
fn day_boundaries_and_leap_days() {
    assert_eq!(format_utc_minute(86_399), "1970-01-01 23:59 UTC");
    assert_eq!(format_utc_minute(86_400), "1970-01-02 00:00 UTC");
    assert_eq!(format_utc_minute(946_684_800), "2000-01-01 00:00 UTC");
    assert_eq!(format_utc_minute(1_582_934_400), "2020-02-29 00:00 UTC");
    assert_eq!(format_utc_minute(1_700_000_000), "2023-11-14 22:13 UTC");
    assert_eq!(format_utc_minute(4_102_444_800), "2100-01-01 00:00 UTC");
}
