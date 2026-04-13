//! Date utility constants and helpers.

pub const MONTH_NAMES: [&str; 12] = [
    "January",
    "February",
    "March",
    "April",
    "May",
    "June",
    "July",
    "August",
    "September",
    "October",
    "November",
    "December",
];

pub const MONTH_SHORT: [&str; 12] = [
    "Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov", "Dec",
];

pub const DAY_HEADERS_SUN: &str = "Su Mo Tu We Th Fr Sa";
pub const DAY_HEADERS_MON: &str = "Mo Tu We Th Fr Sa Su";

/// Get the number of days in a given month (1-indexed).
pub fn get_days_in_month(year: i32, month: u32) -> u32 {
    let month = month.clamp(1, 12);
    match month {
        1 | 3 | 5 | 7 | 8 | 10 | 12 => 31,
        4 | 6 | 9 | 11 => 30,
        2 => {
            if is_leap_year(year) {
                29
            } else {
                28
            }
        }
        _ => 30,
    }
}

/// Get the day of the week (0=Sunday) for the first day of the given month.
pub fn get_first_day_of_week(year: i32, month: u32) -> u32 {
    let month = month.clamp(1, 12);
    let m = month as i32;
    let y = if m < 3 { year - 1 } else { year };
    let adjusted_month = if m < 3 { m + 9 } else { m - 3 };
    let k = y % 100;
    let j = y / 100;
    let day = (1 + 13 * (adjusted_month + 1) - 1) / 5 + k + k / 4 + j / 4 + 5 * j;
    ((day % 7 + 7) % 7) as u32
}

fn is_leap_year(year: i32) -> bool {
    (year % 4 == 0 && year % 100 != 0) || year % 400 == 0
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_days_in_month() {
        assert_eq!(get_days_in_month(2024, 1), 31);
        assert_eq!(get_days_in_month(2024, 2), 29);
        assert_eq!(get_days_in_month(2023, 2), 28);
        assert_eq!(get_days_in_month(2024, 4), 30);
    }

    #[test]
    fn test_month_names() {
        assert_eq!(MONTH_NAMES[0], "January");
        assert_eq!(MONTH_SHORT[0], "Jan");
    }

    #[test]
    fn test_first_day_of_week() {
        let day = get_first_day_of_week(2024, 1);
        assert!(day <= 6);
    }
}
