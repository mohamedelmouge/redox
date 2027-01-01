//! The taskbar clock's inputs: a UTC offset from `/etc/tz` and the local
//! time built from it. Kept here, apart from the window server, so the
//! arithmetic can be tested on the host.

/// A UTC offset in whole hours, read from the text of `/etc/tz`.
///
/// The file is an integer written when the image is built, so a zone whose
/// offset is not a whole hour (India, Iran, Nepal) cannot be expressed here. It
/// is not rounded behind the reader's back either: anything that is not a
/// plausible whole-hour offset is rejected and the clock shows UTC. Supporting
/// those zones needs a minutes-based offset and a zone table, which the shell
/// does not have yet; this is a deliberate limit, not an accident.
///
/// Rejecting junk also keeps the arithmetic below far from overflow.
pub fn tz_from(text: &str) -> i64 {
    text.trim()
        .parse::<i64>()
        .ok()
        .filter(|hours| (-24..=24).contains(hours))
        .unwrap_or(0)
}

/// The offset these functions work with: whatever the caller passed, clamped
/// to a plausible range. `tz_from` guards the `/etc/tz` path, but these are
/// public functions and a caller can hand them any i64 at all, so the guard
/// belongs here too rather than only at the file.
fn sane(offset: i64) -> i64 {
    offset.clamp(-24, 24)
}

/// Local hours and minutes for a wall clock reading, given seconds since the
/// epoch and the offset in whole hours.
pub fn clock_from(secs: u64, offset: i64) -> (u8, u8) {
    // i128: `secs` is a u64, and a reading near u64::MAX is more seconds than
    // an i64 holds, so the widening happens before any arithmetic.
    let minutes = secs as i128 / 60 + sane(offset) as i128 * 60;
    let day = 24 * 60;
    let local = minutes.rem_euclid(day) as i64;
    ((local / 60) as u8, (local % 60) as u8)
}

/// Local day and month for the same reading.
pub fn date_from(secs: u64, offset: i64) -> (u8, u8) {
    // Same widening as `clock_from`, and for the same reason: the old code cast
    // `secs` to i64 before taking the day remainder, which wraps for a reading
    // above i64::MAX and lands on a day that never existed.
    let total = secs as i128 + sane(offset) as i128 * 3600;
    let days = total.div_euclid(86400) as i64;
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
    fn month_ends_and_leap_days_come_out_right() {
        // Midnight UTC on the day in question, so the answer is the day itself.
        let day = |secs: u64, off: i64| date_from(secs, off);
        assert_eq!(day(1_777_507_200, 0), (30, 4), "2026-04-30 is a 30-day month end");
        assert_eq!(day(1_782_777_600, 0), (30, 6), "2026-06-30 is a 30-day month end");
        assert_eq!(day(1_772_236_800, 0), (28, 2), "2026-02-28, the year before a leap year");
        assert_eq!(day(1_709_164_800, 0), (29, 2), "2024-02-29, the leap day");
        assert_eq!(day(1_709_164_800 + 86400, 0), (1, 3), "the day after a leap day");
        // 2027-01-01 is the day after 2026-12-31, with no leap day in between.
        assert_eq!(day(1_798_761_600, 0), (1, 1));
        assert_eq!(day(1_798_761_600 - 86400, 0), (31, 12));
    }

    #[test]
    fn a_negative_offset_moves_the_date_back_over_a_year_boundary() {
        // 2026-12-31 00:00 UTC is 2026-12-30 19:00 at -5.
        let secs = 1_798_675_200;
        assert_eq!(date_from(secs, 0), (31, 12));
        assert_eq!(date_from(secs, -5), (30, 12));
        assert_eq!(clock_from(secs, -5), (19, 0));
        // The epoch itself, five hours west, is still 1969.
        assert_eq!(date_from(0, -5), (31, 12));
        assert_eq!(clock_from(0, -5), (19, 0));
        assert_eq!(date_from(0, 0), (1, 1));
    }

    #[test]
    fn the_extremes_of_the_offset_are_the_same_day_boundary() {
        for off in [24, -24] {
            let (h, m) = clock_from(0, off);
            assert!(h < 24, "hour {h} out of range at offset {off}");
            assert!(m < 60);
            let (d, mo) = date_from(0, off);
            assert!((1..=31).contains(&d) && (1..=12).contains(&mo), "date {d}/{mo} at offset {off}");
        }
        assert_eq!(clock_from(0, 24), (0, 0));
        // +24 hours from the epoch is the next day, not the same one.
        assert_eq!(date_from(0, 24), (2, 1));
        assert_eq!(clock_from(0, -24), (0, 0));
        assert_eq!(date_from(0, -24), (31, 12));
        // An offset outside the plausible range is clamped, not multiplied in.
        assert_eq!(clock_from(0, i64::MAX), clock_from(0, 24));
        assert_eq!(date_from(0, i64::MIN), date_from(0, -24));
    }

    #[test]
    fn a_reading_past_the_end_of_i64_still_lands_on_a_real_day() {
        // u64::MAX is more seconds than an i64 holds, which is exactly where the
        // old cast wrapped. The answer only has to be a real day and month.
        for secs in [i64::MAX as u64, u64::MAX] {
            let (d, m) = date_from(secs, 0);
            assert!((1..=31).contains(&d), "day {d} at {secs}");
            assert!((1..=12).contains(&m), "month {m} at {secs}");
            let (h, mi) = clock_from(secs, 0);
            assert!(h < 24 && mi < 60);
            // And with an offset, which is the second half of the same sum.
            let (d2, m2) = date_from(secs, 5);
            assert!((1..=31).contains(&d2) && (1..=12).contains(&m2));
        }
        // One second either side of a day boundary must not agree.
        assert_ne!(date_from(86_400, 0), date_from(86_399, 0));
    }

    #[test]
    fn a_half_hour_zone_is_rejected_rather_than_rounded() {
        // /etc/tz holds a whole number of hours. India is +5:30 and cannot be
        // written there, so it must not be quietly turned into +5 or +6.
        assert_eq!(tz_from("5.5"), 0);
        assert_eq!(tz_from("+05:30"), 0);
        assert_eq!(tz_from("5"), 5);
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
