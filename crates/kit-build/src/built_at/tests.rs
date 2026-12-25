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

fn is_leap(year: i32) -> bool {
    year % 4 == 0 && (year % 100 != 0 || year % 400 == 0)
}

fn days_in_month(year: i32, month: u32) -> u32 {
    match month {
        1 | 3 | 5 | 7 | 8 | 10 | 12 => 31,
        4 | 6 | 9 | 11 => 30,
        2 if is_leap(year) => 29,
        2 => 28,
        _ => panic!("month {month}"),
    }
}

#[test]
fn every_unix_day_through_2400_matches_gregorian() {
    let mut days = 0_u64;
    let mut year = 1970_i32;
    let mut month = 1_u32;
    let mut day = 1_u32;
    while year < 2400 {
        let formatted = format_utc_minute(days * 86_400);
        let expected = format!("{year:04}-{month:02}-{day:02} 00:00 UTC");
        assert_eq!(formatted, expected, "unix day {days}");
        day += 1;
        if day > days_in_month(year, month) {
            day = 1;
            month += 1;
            if month > 12 {
                month = 1;
                year += 1;
            }
        }
        days += 1;
    }
}
