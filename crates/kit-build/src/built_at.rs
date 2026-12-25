//! UTC `YYYY-MM-DD HH:MM UTC` for `BUILT_AT`, from `SystemTime`.

use std::time::{SystemTime, UNIX_EPOCH};

/// Current UTC time, truncated to the minute.
pub(crate) fn now_utc_minute() -> String {
    let secs = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0);
    format_utc_minute(secs)
}

/// `unix_secs` since the Unix epoch, seconds discarded.
pub(crate) fn format_utc_minute(unix_secs: u64) -> String {
    let minute_of_day = (unix_secs / 60) % (24 * 60);
    let hour = minute_of_day / 60;
    let minute = minute_of_day % 60;
    let (year, month, day) = civil_from_unix_days((unix_secs / 86_400) as i64);
    format!("{year:04}-{month:02}-{day:02} {hour:02}:{minute:02} UTC")
}

/// Days since the Unix epoch → UTC Gregorian date. Howard Hinnant's
/// civil-from-days (days counted from 0000-03-01). Hand-written so
/// kit-build stays a tiny build-dep: no datetime crate, and the
/// workspace wasm32 clippy pass still builds this crate.
fn civil_from_unix_days(unix_days: i64) -> (i32, u32, u32) {
    let z = unix_days + 719_468;
    let era = if z >= 0 { z } else { z - 146_096 } / 146_097;
    let doe = (z - era * 146_097) as u32;
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let y = i64::from(yoe) + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = doy - (153 * mp + 2) / 5 + 1;
    let m = if mp < 10 { mp + 3 } else { mp - 9 };
    let y = if m <= 2 { y + 1 } else { y };
    (y as i32, m, d)
}

#[cfg(test)]
mod tests;
