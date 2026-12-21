//! The date as it stands in the documents: `2026-12-21`.

const DAY: i64 = 24 * 60 * 60;
/// Days from the first of March of the year 0 to the first of January 1970.
const TO_1970: i64 = 719_468;
/// The calendar repeats itself after 400 years.
const DAYS_OF_400_YEARS: i64 = 146_097;

/// The day of a moment, given in seconds since 1970 and moved to the time zone of its place.
pub fn day(seconds: i64) -> String {
    // The year starts in March here, so that a leap day is the last day of its year.
    let days = seconds.div_euclid(DAY) + TO_1970;
    let day = days.rem_euclid(DAYS_OF_400_YEARS);
    let year = (day - day / 1460 + day / 36_524 - day / 146_096) / 365;
    let day = day - (365 * year + year / 4 - year / 100);
    let month = (5 * day + 2) / 153;
    let day = day - (153 * month + 2) / 5 + 1;
    let month = if month < 10 { month + 3 } else { month - 9 };
    let year = year + days.div_euclid(DAYS_OF_400_YEARS) * 400 + i64::from(month <= 2);
    format!("{year:04}-{month:02}-{day:02}")
}

/// Whether the text has the form of a date.
pub fn is_date(text: &str) -> bool {
    let bytes = text.as_bytes();
    let mut places = bytes.iter().enumerate();
    bytes.len() == 10
        && places.all(|(place, byte)| match place {
            4 | 7 => *byte == b'-',
            _ => byte.is_ascii_digit(),
        })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_day_of_a_moment_is_found_also_around_leap_days() {
        for (seconds, expected) in [
            (0, "1970-01-01"),
            (-1, "1969-12-31"),
            (951_782_399, "2000-02-28"),
            (951_782_400, "2000-02-29"),
            (951_868_800, "2000-03-01"),
            (1_797_811_200, "2026-12-21"),
            (1_798_761_599, "2026-12-31"),
            (1_798_761_600, "2027-01-01"),
            (4_107_542_400, "2100-03-01"),
        ] {
            assert_eq!(day(seconds), expected);
            assert!(is_date(expected));
        }
        for other in ["", "2026-12-1", "2026/12/21", "21-12-2026", "2026-12-21 "] {
            assert!(!is_date(other), "{other}");
        }
    }
}
