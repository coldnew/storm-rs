//! Calendar behavior — keyboard-navigable date picker.

use crate::input::types::{KeyEvent, KeyName};

/// Information about a specific day in the calendar.
#[derive(Debug, Clone)]
pub struct CalendarDayInfo {
    pub day: usize,
    pub is_selected: bool,
    pub is_today: bool,
    pub is_disabled: bool,
    pub is_in_range: bool,
    pub is_current_month: bool,
}

/// Calendar behavior state and handler.
pub struct CalendarBehavior {
    pub year: i32,
    pub month: u32,
    pub selected_day: Option<usize>,
    pub week_starts_on: u32,
    disabled_dates_fn: Option<Box<dyn Fn(i32, u32, usize) -> bool>>,
}

impl CalendarBehavior {
    pub fn new(year: i32, month: u32) -> Self {
        Self {
            year,
            month: month.clamp(1, 12),
            selected_day: None,
            week_starts_on: 0,
            disabled_dates_fn: None,
        }
    }

    pub fn with_selected_day(mut self, day: Option<usize>) -> Self {
        self.selected_day = day;
        self
    }

    pub fn with_week_starts_on(mut self, day: u32) -> Self {
        self.week_starts_on = day;
        self
    }

    pub fn set_disabled_dates_fn(&mut self, f: Box<dyn Fn(i32, u32, usize) -> bool>) {
        self.disabled_dates_fn = Some(f);
    }

    pub fn days_in_month(&self) -> usize {
        days_in_month(self.year, self.month)
    }

    pub fn first_day_of_week(&self) -> u32 {
        first_day_of_week(self.year, self.month, self.week_starts_on)
    }

    fn is_day_disabled(&self, day: usize) -> bool {
        self.disabled_dates_fn
            .as_ref()
            .map_or(false, |f| f(self.year, self.month, day))
    }

    fn find_next_day(&self, start: usize, direction: i32, step: usize) -> usize {
        let max = self.days_in_month();
        let mut next = start as i32 + step as i32 * direction;
        if next < 1 || next > max as i32 {
            return start;
        }
        let mut attempts = 0;
        while self.is_day_disabled(next as usize) && attempts < max {
            next += direction;
            if next < 1 || next > max as i32 {
                return start;
            }
            attempts += 1;
        }
        next as usize
    }

    pub fn prev_month(&mut self) {
        if self.month == 1 {
            self.year -= 1;
            self.month = 12;
        } else {
            self.month -= 1;
        }
    }

    pub fn next_month(&mut self) {
        if self.month == 12 {
            self.year += 1;
            self.month = 1;
        } else {
            self.month += 1;
        }
    }

    pub fn get_day_props(&self, day: usize) -> CalendarDayInfo {
        CalendarDayInfo {
            day,
            is_selected: self.selected_day == Some(day),
            is_today: false,
            is_disabled: self.is_day_disabled(day),
            is_in_range: false,
            is_current_month: true,
        }
    }

    /// Handle a keyboard event. Returns true if the event was consumed.
    pub fn handle_key(&mut self, event: &KeyEvent) -> bool {
        let day = match self.selected_day {
            Some(d) => d,
            None => return false,
        };
        let max = self.days_in_month();

        match event.name {
            KeyName::Left => {
                if day > 1 {
                    let next = self.find_next_day(day, -1, 1);
                    if !self.is_day_disabled(next) {
                        self.selected_day = Some(next);
                    }
                }
                true
            }
            KeyName::Right => {
                if day < max {
                    let next = self.find_next_day(day, 1, 1);
                    if !self.is_day_disabled(next) {
                        self.selected_day = Some(next);
                    }
                }
                true
            }
            KeyName::Up => {
                if day > 7 {
                    let next = self.find_next_day(day, -1, 7);
                    if !self.is_day_disabled(next) {
                        self.selected_day = Some(next);
                    }
                } else {
                    self.prev_month();
                }
                true
            }
            KeyName::Down => {
                if day + 7 <= max {
                    let next = self.find_next_day(day, 1, 7);
                    if !self.is_day_disabled(next) {
                        self.selected_day = Some(next);
                    }
                } else {
                    self.next_month();
                }
                true
            }
            KeyName::PageUp => {
                self.prev_month();
                true
            }
            KeyName::PageDown => {
                self.next_month();
                true
            }
            _ => false,
        }
    }
}

fn days_in_month(year: i32, month: u32) -> usize {
    match month {
        1 | 3 | 5 | 7 | 8 | 10 | 12 => 31,
        4 | 6 | 9 | 11 => 30,
        2 => {
            if (year % 4 == 0 && year % 100 != 0) || year % 400 == 0 {
                29
            } else {
                28
            }
        }
        _ => 30,
    }
}

fn first_day_of_week(year: i32, month: u32, week_starts_on: u32) -> u32 {
    let day_one = if month <= 2 { year - 1 } else { year };
    let m = if month <= 2 { month + 9 } else { month - 3 };
    let y = (day_one % 100) as u32;
    let c = (day_one / 100) as u32;
    let dow = (13 * m - 1 + y + y / 4 + c / 4 - 2 * c) % 7;
    let raw = (dow + 7) % 7;
    if week_starts_on == 1 {
        if raw == 0 {
            6
        } else {
            raw - 1
        }
    } else {
        raw
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_days_in_month() {
        assert_eq!(days_in_month(2024, 1), 31);
        assert_eq!(days_in_month(2024, 2), 29);
        assert_eq!(days_in_month(2023, 2), 28);
        assert_eq!(days_in_month(2024, 4), 30);
    }

    #[test]
    fn test_calendar_navigation() {
        let mut cal = CalendarBehavior::new(2024, 6).with_selected_day(Some(15));
        let key = KeyEvent {
            name: KeyName::Left,
            char: None,
            code: None,
            ctrl: false,
            alt: false,
            shift: false,
            meta: false,
            sequence: String::new(),
        };
        cal.handle_key(&key);
        assert_eq!(cal.selected_day, Some(14));
    }
}
