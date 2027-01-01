//! The taskbar clock's inputs: a UTC offset from `/etc/tz` and the local
//! time built from it. Kept here, apart from the window server, so the
//! arithmetic can be tested on the host.

/// A UTC offset in whole hours, read from the text of `/etc/tz`.
///
/// Anything that is not a plausible offset is treated as no offset at all: the
/// clock then shows UTC. That also keeps the multiplication below far from
/// overflow, so a junk file cannot panic the shell.
pub fn tz_from(text: &str) -> i64 {
    text.trim()
        .parse::<i64>()
        .ok()
        .filter(|hours| (-24..=24).contains(hours))
        .unwrap_or(0)
}

/// Local hours and minutes for a wall clock reading, given seconds since the
/// epoch and the offset in whole hours.
pub fn clock_from(secs: u64, offset: i64) -> (u8, u8) {
    let minutes = (secs / 60) as i64 + offset * 60;
    let day = 24 * 60;
    let local = minutes.rem_euclid(day) as u64;
    ((local / 60) as u8, (local % 60) as u8)
}

/// Local day and month for the same reading.
pub fn date_from(secs: u64, offset: i64) -> (u8, u8) {
    let days = (secs / 86400) as i64 + (offset * 3600 + secs as i64 % 86400).div_euclid(86400);
    // Civil date from days since 1970-01-01 (Howard Hinnant's algorithm).
    let z = days + 719468;
    let era = z.div_euclid(146097);
    let doe = z - era * 146097;
    let yoe = (doe - doe / 1460 + doe / 36524 - doe / 146096) / 365;
    let y = yoe + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = doy - (153 * mp + 2) / 5 + 1;
    let m = if mp < 10 { mp + 3 } else { mp - 9 };
    let _ = y;
    (d as u8, m as u8)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_missing_or_junk_offset_is_utc() {
        assert_eq!(tz_from(""), 0);
        assert_eq!(tz_from("+2"), 2, "a leading plus is still a number");
        assert_eq!(tz_from("2h"), 0);
        assert_eq!(tz_from("nonsense"), 0);
        assert_eq!(tz_from("2"), 2);
        assert_eq!(tz_from(" -5 \n"), -5);
    }

    #[test]
    fn an_absurd_offset_cannot_overflow_the_clock() {
        // 9_223_372_036_854_775_807 parses as i64, and * 60 would overflow a
        // debug build. It is rejected, so the clock stays on UTC.
        assert_eq!(tz_from("9223372036854775807"), 0);
        assert_eq!(tz_from("-9223372036854775808"), 0);
        assert_eq!(tz_from("100"), 0);
        let (h, m) = clock_from(0, tz_from("9223372036854775807"));
        assert_eq!((h, m), (0, 0));
    }

    #[test]
    fn the_offset_moves_the_clock_and_the_date_across_midnight() {
        // 2026-12-31 23:30 UTC is 2027-01-01 01:30 at +2.
        let secs = 1_798_759_800;
        assert_eq!(clock_from(secs, 0), (23, 30));
        assert_eq!(clock_from(secs, 2), (1, 30));
        assert_eq!(date_from(secs, 0), (31, 12));
        assert_eq!(date_from(secs, 2), (1, 1));
    }
}
