//! Times as the CLI prints them: UTC, to the second.

use minifactory_model::Timestamp;

/// The calendar date and the time of day of `at`, in UTC, as year, month, day, hour, minute
/// and second. Computed here so no date library is needed for two formats (Howard
/// Hinnant's days-to-civil algorithm).
fn civil(at: Timestamp) -> (u64, u64, u64, u64, u64, u64) {
    let seconds = at.as_unix_seconds();
    let days = seconds / 86_400;
    let rest = seconds % 86_400;
    let (hour, minute, second) = (rest / 3600, rest % 3600 / 60, rest % 60);
    let z = days + 719_468;
    let era = z / 146_097;
    let doe = z - era * 146_097;
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let day = doy - (153 * mp + 2) / 5 + 1;
    let month = if mp < 10 { mp + 3 } else { mp - 9 };
    let year = yoe + era * 400 + u64::from(month <= 2);
    (year, month, day, hour, minute, second)
}

/// `YYYY-MM-DDTHH:MM:SSZ`.
pub fn utc(at: Timestamp) -> String {
    let (year, month, day, hour, minute, second) = civil(at);
    format!("{year:04}-{month:02}-{day:02}T{hour:02}:{minute:02}:{second:02}Z")
}

/// `YYYY-MM-DD HH:MM UTC`: [`utc`] to the minute, for the places a human reads a date.
pub fn readable(at: Timestamp) -> String {
    let (year, month, day, hour, minute, _) = civil(at);
    format!("{year:04}-{month:02}-{day:02} {hour:02}:{minute:02} UTC")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn known_dates_print_as_utc() {
        for (seconds, text) in [
            (0, "1970-01-01T00:00:00Z"),
            (951_782_400, "2000-02-29T00:00:00Z"),
            (1_700_000_000, "2023-11-14T22:13:20Z"),
            (4_107_542_399, "2100-02-28T23:59:59Z"),
        ] {
            assert_eq!(utc(Timestamp::from_unix_seconds(seconds)), text);
        }
    }

    #[test]
    fn readable_dates_drop_the_seconds() {
        for (seconds, text) in [
            (0, "1970-01-01 00:00 UTC"),
            (1_700_000_000, "2023-11-14 22:13 UTC"),
        ] {
            assert_eq!(readable(Timestamp::from_unix_seconds(seconds)), text);
        }
    }
}
