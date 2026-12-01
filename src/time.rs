//! Dutch local time (Europe/Amsterdam) from the Unix seconds `clock.now` gives.
//!
//! SolidCraft gives plugins UTC only, so the zone's rules are built in: CET (UTC+1), and CEST
//! (UTC+2) from the last Sunday of March to the last Sunday of October, switching at 01:00 UTC,
//! as the EU has done since 1996.

/// Days since 1970-01-01 of a date (proleptic Gregorian calendar).
fn days_from_civil(year: i64, month: u32, day: u32) -> i64 {
    let y = if month <= 2 { year - 1 } else { year };
    let era = y.div_euclid(400);
    let yoe = y - era * 400;
    let m = month as i64;
    let doy = (153 * (if m > 2 { m - 3 } else { m + 9 }) + 2) / 5 + day as i64 - 1;
    let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy;
    era * 146097 + doe - 719468
}

/// The date of a day number since 1970-01-01.
fn civil_from_days(days: i64) -> (i64, u32, u32) {
    let z = days + 719468;
    let era = z.div_euclid(146097);
    let doe = z - era * 146097;
    let yoe = (doe - doe / 1460 + doe / 36524 - doe / 146096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let day = (doy - (153 * mp + 2) / 5 + 1) as u32;
    let month = if mp < 10 { mp + 3 } else { mp - 9 } as u32;
    (if month <= 2 { yoe + era * 400 + 1 } else { yoe + era * 400 }, month, day)
}

/// The day number of the last Sunday of a month.
fn last_sunday(year: i64, month: u32) -> i64 {
    let last = if month == 12 { days_from_civil(year + 1, 1, 1) } else { days_from_civil(year, month + 1, 1) } - 1;
    // 1970-01-01 was a Thursday: weekday 0 is Sunday.
    let weekday = (last + 4).rem_euclid(7);
    last - weekday
}

/// The UTC offset in seconds of Amsterdam at Unix time `utc`.
pub fn amsterdam_offset(utc: i64) -> i64 {
    let (year, _, _) = civil_from_days(utc.div_euclid(86_400));
    let start = last_sunday(year, 3) * 86_400 + 3_600;
    let end = last_sunday(year, 10) * 86_400 + 3_600;
    if (start..end).contains(&utc) { 7_200 } else { 3_600 }
}

/// `YYYY-MM-DD HH:MM` in Amsterdam time.
pub fn amsterdam_stamp(utc: u64) -> String {
    let local = utc as i64 + amsterdam_offset(utc as i64);
    let (year, month, day) = civil_from_days(local.div_euclid(86_400));
    let seconds = local.rem_euclid(86_400);
    format!("{year:04}-{month:02}-{day:02} {:02}:{:02}", seconds / 3_600, seconds % 3_600 / 60)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Unix seconds of a UTC date and time.
    fn utc(year: i64, month: u32, day: u32, hour: i64, minute: i64) -> u64 {
        (days_from_civil(year, month, day) * 86_400 + hour * 3_600 + minute * 60) as u64
    }

    #[test]
    fn dates_round_trip() {
        assert_eq!(days_from_civil(1970, 1, 1), 0);
        assert_eq!(civil_from_days(0), (1970, 1, 1));
        assert_eq!(civil_from_days(days_from_civil(2024, 2, 29)), (2024, 2, 29));
        assert_eq!(civil_from_days(days_from_civil(2026, 12, 31)), (2026, 12, 31));
    }

    #[test]
    fn last_sundays() {
        assert_eq!(civil_from_days(last_sunday(2026, 3)), (2026, 3, 29));
        assert_eq!(civil_from_days(last_sunday(2026, 10)), (2026, 10, 25));
        assert_eq!(civil_from_days(last_sunday(2027, 3)), (2027, 3, 28));
    }

    #[test]
    fn winter_is_utc_plus_one() {
        assert_eq!(amsterdam_stamp(utc(2026, 12, 1, 17, 5)), "2026-12-01 18:05");
        assert_eq!(amsterdam_stamp(utc(2026, 12, 31, 23, 30)), "2027-01-01 00:30");
    }

    #[test]
    fn summer_is_utc_plus_two() {
        assert_eq!(amsterdam_stamp(utc(2026, 7, 14, 10, 0)), "2026-07-14 12:00");
    }

    #[test]
    fn the_switches_happen_at_one_utc() {
        // Spring: 01:59 CET is followed by 03:00 CEST.
        assert_eq!(amsterdam_stamp(utc(2026, 3, 29, 0, 59)), "2026-03-29 01:59");
        assert_eq!(amsterdam_stamp(utc(2026, 3, 29, 1, 0)), "2026-03-29 03:00");
        // Autumn: 02:59 CEST is followed by 02:00 CET.
        assert_eq!(amsterdam_stamp(utc(2026, 10, 25, 0, 59)), "2026-10-25 02:59");
        assert_eq!(amsterdam_stamp(utc(2026, 10, 25, 1, 0)), "2026-10-25 02:00");
    }
}
