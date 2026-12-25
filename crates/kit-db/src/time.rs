//! [`UtcMillis`]: the one form timestamps are stored in.
//!
//! RFC 3339, UTC, milliseconds, `Z` (`2026-10-18T12:00:00.123Z`). Stored
//! values compare as text in time order only if every write and every query
//! bound uses it, so parse once at the edge and pass the type around.

use std::fmt;
use std::str::FromStr;

use jiff::civil::DateTime;
use jiff::tz::TimeZone;
use jiff::{Timestamp, civil};

use crate::error::Error;

/// A UTC instant at millisecond precision. `Display` is the stored form.
///
/// `Ord` matches the text order of the stored form only for years 0000–9999:
/// outside them the year gets a sign and more digits (`+10000-…`, `-0001-…`),
/// and text comparison no longer follows time.
///
/// Wraps [`Timestamp`]. jiff's own `Display` trims the fraction; this type
/// always prints three millisecond digits. `Timestamp::MAX` is
/// `9999-12-30T22:00:00.999999999Z`, so a UTC instant on 9999-12-31 does
/// not parse.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct UtcMillis(Timestamp);

/// Offset-less inputs, read as UTC.
const NAIVE_FORMATS: &[&str] = &[
    "%Y-%m-%dT%H:%M:%S%.f",
    "%Y-%m-%dT%H:%M:%S",
    "%Y-%m-%d %H:%M:%S",
    "%Y-%m-%dT%H:%M",
];

impl UtcMillis {
    pub fn now() -> Self {
        Self::from(Timestamp::now())
    }

    pub fn as_timestamp(self) -> Timestamp {
        self.0
    }

    pub fn timestamp_millis(self) -> i64 {
        self.0.as_millisecond()
    }

    /// The calendar day of this instant in the device's local time zone.
    pub fn local_date(self) -> civil::Date {
        self.0.to_zoned_datetime(TimeZone::system()).date()
    }
}

/// Truncates toward the past to milliseconds, like the stored form.
impl From<Timestamp> for UtcMillis {
    fn from(at: Timestamp) -> Self {
        Self(truncate_to_millis(at))
    }
}

/// RFC 3339 with any offset, or an offset-less ISO-8601 datetime read as
/// UTC. Surrounding whitespace is ignored.
impl FromStr for UtcMillis {
    type Err = Error;

    fn from_str(raw: &str) -> Result<Self, Error> {
        let raw = raw.trim();
        if raw.is_empty() {
            return Err(Error::EmptyTimestamp);
        }
        parse_instant(raw)
            .map(Self::from)
            .ok_or(Error::InvalidTimestamp)
    }
}

impl fmt::Display for UtcMillis {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.0.strftime("%Y-%m-%dT%H:%M:%S%.3fZ"))
    }
}

/// The local calendar day of a stored RFC 3339 value; `None` if it isn't one.
pub fn local_date_of(rfc3339: &str) -> Option<civil::Date> {
    parse_timestamp(rfc3339).map(|at| UtcMillis::from(at).local_date())
}

fn truncate_to_millis(at: Timestamp) -> Timestamp {
    let nanos = at.as_nanosecond();
    let truncated = nanos.div_euclid(1_000_000) * 1_000_000;
    // Timestamp::MIN/MAX leave room for a ±26h offset, so truncating an
    // in-range instant stays in range and `from_nanosecond` cannot fail.
    // Clamp to a bound rather than keep sub-millisecond precision if that
    // ever changes.
    Timestamp::from_nanosecond(truncated).unwrap_or(if truncated < 0 {
        Timestamp::MIN
    } else {
        Timestamp::MAX
    })
}

fn parse_instant(raw: &str) -> Option<Timestamp> {
    if let Some(at) = parse_timestamp(raw) {
        return Some(at);
    }
    NAIVE_FORMATS.iter().find_map(|format| {
        DateTime::strptime(format, raw)
            .ok()
            .and_then(datetime_as_utc)
    })
}

fn parse_timestamp(raw: &str) -> Option<Timestamp> {
    if let Ok(at) = raw.parse() {
        return Some(at);
    }
    if raw.bytes().any(|b| b.is_ascii_lowercase()) {
        return raw.to_ascii_uppercase().parse().ok();
    }
    None
}

fn datetime_as_utc(dt: DateTime) -> Option<Timestamp> {
    dt.to_zoned_datetime(TimeZone::UTC)
        .ok()
        .map(|zdt| zdt.timestamp())
}

#[cfg(test)]
mod tests;
