use jiff::Timestamp;

use super::*;

/// Frozen from the chrono `UtcMillis` parser. Input → stored form, or the
/// typed error. The jiff swap must keep every row.
#[derive(Debug)]
enum Expect {
    Stored(&'static str),
    Empty,
    Invalid,
}

const CORPUS: &[(&str, Expect)] = &[
    (
        "2026-10-18T12:00:00.123Z",
        Expect::Stored("2026-10-18T12:00:00.123Z"),
    ),
    (
        "2026-10-18T12:00:00Z",
        Expect::Stored("2026-10-18T12:00:00.000Z"),
    ),
    (
        "2026-10-18T12:00:00.1Z",
        Expect::Stored("2026-10-18T12:00:00.100Z"),
    ),
    (
        "2026-10-18T12:00:00.12Z",
        Expect::Stored("2026-10-18T12:00:00.120Z"),
    ),
    (
        "2026-10-18T12:00:00.1234Z",
        Expect::Stored("2026-10-18T12:00:00.123Z"),
    ),
    (
        "2026-10-18T12:00:00.12345Z",
        Expect::Stored("2026-10-18T12:00:00.123Z"),
    ),
    (
        "2026-10-18T12:00:00.123456Z",
        Expect::Stored("2026-10-18T12:00:00.123Z"),
    ),
    (
        "2026-10-18T12:00:00.1234567Z",
        Expect::Stored("2026-10-18T12:00:00.123Z"),
    ),
    (
        "2026-10-18T12:00:00.12345678Z",
        Expect::Stored("2026-10-18T12:00:00.123Z"),
    ),
    (
        "2026-10-18T12:00:00.123456789Z",
        Expect::Stored("2026-10-18T12:00:00.123Z"),
    ),
    (
        "2026-10-18T12:00:00.000Z",
        Expect::Stored("2026-10-18T12:00:00.000Z"),
    ),
    (
        "2026-10-18T12:00:00.999Z",
        Expect::Stored("2026-10-18T12:00:00.999Z"),
    ),
    (
        "2026-10-18T12:00:00.9995Z",
        Expect::Stored("2026-10-18T12:00:00.999Z"),
    ),
    (
        "2026-10-18T12:00:00.9999Z",
        Expect::Stored("2026-10-18T12:00:00.999Z"),
    ),
    (
        "2026-10-18T12:00:00.100Z",
        Expect::Stored("2026-10-18T12:00:00.100Z"),
    ),
    (
        "2026-10-18T12:00:00.001Z",
        Expect::Stored("2026-10-18T12:00:00.001Z"),
    ),
    (
        "2026-10-18T12:00:00.010Z",
        Expect::Stored("2026-10-18T12:00:00.010Z"),
    ),
    (
        "2026-10-18T12:00:00.0001Z",
        Expect::Stored("2026-10-18T12:00:00.000Z"),
    ),
    (
        "2026-10-18T12:00:00.0009Z",
        Expect::Stored("2026-10-18T12:00:00.000Z"),
    ),
    (
        "2026-10-18T12:00:00.0005Z",
        Expect::Stored("2026-10-18T12:00:00.000Z"),
    ),
    (
        "2026-10-18t12:00:00.123z",
        Expect::Stored("2026-10-18T12:00:00.123Z"),
    ),
    (
        "2026-10-18T12:00:00.123z",
        Expect::Stored("2026-10-18T12:00:00.123Z"),
    ),
    (
        "2026-10-18T05:00:00.123-07:00",
        Expect::Stored("2026-10-18T12:00:00.123Z"),
    ),
    (
        "2026-10-18T05:00:00.123456-07:00",
        Expect::Stored("2026-10-18T12:00:00.123Z"),
    ),
    (
        "2026-10-18T12:00:00.123456-07:00",
        Expect::Stored("2026-10-18T19:00:00.123Z"),
    ),
    (
        "2026-10-18T12:00:00.123+00:00",
        Expect::Stored("2026-10-18T12:00:00.123Z"),
    ),
    (
        "2026-10-18T13:00:00.123+01:00",
        Expect::Stored("2026-10-18T12:00:00.123Z"),
    ),
    (
        "2026-10-18T12:00:00.123-00:00",
        Expect::Stored("2026-10-18T12:00:00.123Z"),
    ),
    (
        "2026-10-18T21:00:00+09:00",
        Expect::Stored("2026-10-18T12:00:00.000Z"),
    ),
    (
        "2026-10-18T12:00:00+00:00",
        Expect::Stored("2026-10-18T12:00:00.000Z"),
    ),
    (
        "2026-10-18 12:00:00Z",
        Expect::Stored("2026-10-18T12:00:00.000Z"),
    ),
    (
        "2026-10-18T12:00:00.5",
        Expect::Stored("2026-10-18T12:00:00.500Z"),
    ),
    (
        "2026-10-18T12:00:00",
        Expect::Stored("2026-10-18T12:00:00.000Z"),
    ),
    (
        "2026-10-18 12:00:00",
        Expect::Stored("2026-10-18T12:00:00.000Z"),
    ),
    (
        "2026-10-18T12:00",
        Expect::Stored("2026-10-18T12:00:00.000Z"),
    ),
    (
        " 2026-10-18T12:00 ",
        Expect::Stored("2026-10-18T12:00:00.000Z"),
    ),
    (
        " 2026-10-18T12:00:00.123Z ",
        Expect::Stored("2026-10-18T12:00:00.123Z"),
    ),
    (
        "\t2026-10-18T12:00:00Z\n",
        Expect::Stored("2026-10-18T12:00:00.000Z"),
    ),
    (
        "2024-02-29T12:00:00.000Z",
        Expect::Stored("2024-02-29T12:00:00.000Z"),
    ),
    (
        "0000-01-01T00:00:00.000Z",
        Expect::Stored("0000-01-01T00:00:00.000Z"),
    ),
    (
        "0001-01-01T00:00:00.000Z",
        Expect::Stored("0001-01-01T00:00:00.000Z"),
    ),
    (
        "1900-01-01T00:00:00.000Z",
        Expect::Stored("1900-01-01T00:00:00.000Z"),
    ),
    (
        "1969-12-31T23:59:59.123Z",
        Expect::Stored("1969-12-31T23:59:59.123Z"),
    ),
    (
        "1969-12-31T23:59:59.123456Z",
        Expect::Stored("1969-12-31T23:59:59.123Z"),
    ),
    (
        "1969-12-31T23:59:59.999Z",
        Expect::Stored("1969-12-31T23:59:59.999Z"),
    ),
    (
        "1970-01-01T00:00:00.000Z",
        Expect::Stored("1970-01-01T00:00:00.000Z"),
    ),
    (
        "2026-10-18T00:00:00.000Z",
        Expect::Stored("2026-10-18T00:00:00.000Z"),
    ),
    (
        "2026-10-18T23:59:59.999Z",
        Expect::Stored("2026-10-18T23:59:59.999Z"),
    ),
    (
        "9999-12-30T22:00:00.999Z",
        Expect::Stored("9999-12-30T22:00:00.999Z"),
    ),
    // jiff Timestamp::MAX is 9999-12-30T22:00:00.999999999Z (room for a
    // +26h offset). Chrono stored 9999-12-31T23:59:59.999Z; jiff cannot.
    ("9999-12-31T23:59:59.999Z", Expect::Invalid),
    // jiff extras: chrono rejected these.
    (
        "2026-10-18T12:00:00.123+0000",
        Expect::Stored("2026-10-18T12:00:00.123Z"),
    ),
    (
        "2026-10-18T12:00:00.123+00",
        Expect::Stored("2026-10-18T12:00:00.123Z"),
    ),
    (
        "2026-10-18T12:00:00.123Z[UTC]",
        Expect::Stored("2026-10-18T12:00:00.123Z"),
    ),
    (
        "2026-10-18T05:00:00.123-07:00[America/Vancouver]",
        Expect::Stored("2026-10-18T12:00:00.123Z"),
    ),
    (
        "2026-10-18T12:00:00.123Z[!UTC]",
        Expect::Stored("2026-10-18T12:00:00.123Z"),
    ),
    (
        "2026-10-18T12:00:00,123Z",
        Expect::Stored("2026-10-18T12:00:00.123Z"),
    ),
    (
        "2026-10-18T12:00:00.123+00:00:30",
        Expect::Stored("2026-10-18T11:59:30.123Z"),
    ),
    (
        "2026-10-18T12:00:00+24:00",
        Expect::Stored("2026-10-17T12:00:00.000Z"),
    ),
    (
        "+002026-10-18T12:00:00.123Z",
        Expect::Stored("2026-10-18T12:00:00.123Z"),
    ),
    (
        "2026-10-18T12:00Z",
        Expect::Stored("2026-10-18T12:00:00.000Z"),
    ),
    (
        "20261018T120000Z",
        Expect::Stored("2026-10-18T12:00:00.000Z"),
    ),
    // chrono accepted 10 fractional digits; jiff does not.
    ("2026-10-18T12:00:00.1234567891Z", Expect::Invalid),
    // chrono stored leap seconds as :60; jiff clamps to :59.
    (
        "2016-12-31T23:59:60Z",
        Expect::Stored("2016-12-31T23:59:59.000Z"),
    ),
    // chrono Display was `-0001-…`. The `-001-…` form does not parse
    // back. Outside 0000–9999 text order.
    (
        "0000-01-01T00:00:00+01:00",
        Expect::Stored("-001-12-31T23:00:00.000Z"),
    ),
    ("2026-10-18T12", Expect::Invalid),
    ("2026-10-18", Expect::Invalid),
    ("2026-10-18 12:00:00.5", Expect::Invalid),
    ("2026-10-18T12:00.5", Expect::Invalid),
    ("", Expect::Empty),
    ("  ", Expect::Empty),
    ("yesterday", Expect::Invalid),
    ("not-a-date", Expect::Invalid),
    ("2026-13-01T00:00:00Z", Expect::Invalid),
    ("2026-00-01T00:00:00Z", Expect::Invalid),
    ("2026-10-18T24:00:00Z", Expect::Invalid),
    ("2026-10-18T12:60:00Z", Expect::Invalid),
    ("2023-02-29T12:00:00.000Z", Expect::Invalid),
    ("0000-01-01", Expect::Invalid),
    ("10000-01-01T00:00:00.000Z", Expect::Invalid),
];

#[test]
fn corpus_matches_and_orders_like_text() {
    let mut parsed = Vec::new();
    let mut mismatches = Vec::new();
    for &(raw, ref expect) in CORPUS {
        match (raw.parse::<UtcMillis>(), expect) {
            (Ok(at), Expect::Stored(stored)) => {
                if at.to_string() != *stored {
                    mismatches.push(format!("{raw:?}: stored {}, expect {stored}", at));
                } else {
                    // Display of a year before 0000 (`-001-…`) does not parse.
                    if let Ok(again) = stored.parse::<UtcMillis>() {
                        assert_eq!(again, at, "{raw:?}");
                    }
                    // Ord matches text order for years 0000–9999.
                    if at
                        .to_string()
                        .as_bytes()
                        .first()
                        .is_some_and(u8::is_ascii_digit)
                    {
                        parsed.push(at);
                    }
                }
            }
            (Ok(at), expect) => {
                mismatches.push(format!("{raw:?}: got Ok({at}), expect {expect:?}"));
            }
            (Err(Error::EmptyTimestamp), Expect::Empty)
            | (Err(Error::InvalidTimestamp), Expect::Invalid) => {}
            (Err(err), expect) => {
                mismatches.push(format!("{raw:?}: got {err:?}, expect {expect:?}"));
            }
        }
    }
    assert!(mismatches.is_empty(), "{}", mismatches.join("\n"));
    let mut by_time = parsed.clone();
    by_time.sort();
    let mut by_text: Vec<String> = parsed.iter().map(ToString::to_string).collect();
    by_text.sort();
    let by_time_text: Vec<String> = by_time.iter().map(ToString::to_string).collect();
    assert_eq!(by_time_text, by_text);
}

fn parse(raw: &str) -> UtcMillis {
    raw.parse().unwrap()
}

#[test]
fn stored_form_is_utc_millis_with_z() {
    let at: Timestamp = "2026-10-18T05:00:00.123456-07:00".parse().unwrap();
    assert_eq!(UtcMillis::from(at).to_string(), "2026-10-18T12:00:00.123Z");
    assert_eq!(
        parse("2026-10-18T05:00:00.123-07:00").to_string(),
        "2026-10-18T12:00:00.123Z"
    );
    assert_eq!(
        parse("2026-10-18T12:00").to_string(),
        "2026-10-18T12:00:00.000Z"
    );
}

#[test]
fn naive_forms_read_as_utc() {
    for raw in [
        "2026-10-18T12:00:00.5",
        "2026-10-18T12:00:00",
        "2026-10-18 12:00:00",
        " 2026-10-18T12:00 ",
    ] {
        assert!(
            parse(raw).to_string().starts_with("2026-10-18T12:00:00."),
            "{raw}"
        );
    }
}

#[test]
fn blank_and_garbage_are_typed_errors() {
    assert!(matches!(
        "  ".parse::<UtcMillis>(),
        Err(Error::EmptyTimestamp)
    ));
    assert!(matches!(
        "yesterday".parse::<UtcMillis>(),
        Err(Error::InvalidTimestamp)
    ));
}

#[test]
fn round_trips_through_the_stored_form_and_orders_like_text() {
    let a = parse("2026-10-18T12:00:00.123Z");
    let b = parse("2026-10-18T12:00:00.124Z");
    assert_eq!(parse(&a.to_string()), a);
    assert!(a < b);
    assert!(a.to_string() < b.to_string());
    assert_eq!(a.timestamp_millis() + 1, b.timestamp_millis());
}

#[test]
fn now_is_already_truncated_to_millis() {
    let now = UtcMillis::now();
    assert_eq!(parse(&now.to_string()), now);
}

#[test]
fn local_date_of_matches_the_type_and_rejects_garbage() {
    let at = parse("2026-10-18T12:00:00.000Z");
    assert_eq!(local_date_of(&at.to_string()), Some(at.local_date()));
    assert_eq!(local_date_of("nope"), None);
    assert_eq!(
        local_date_of("2026-10-18T12:00:00.000Z[UTC]"),
        Some(at.local_date())
    );
    let noon = local_date_of("2026-06-15T12:00:00Z").unwrap();
    let day = jiff::civil::date(2026, 6, 15);
    let days = noon.since(day).expect("dates in range").get_days();
    assert!(days.abs() <= 1, "{noon} vs {day}");
}
