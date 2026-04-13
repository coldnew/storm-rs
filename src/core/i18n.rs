//! Internationalization (i18n) support.

use std::collections::HashMap;

/// Plural category.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PluralCategory {
    Zero,
    One,
    Two,
    Few,
    Many,
    Other,
}

/// Plural rule function.
pub type PluralRuleFn = fn(f64) -> PluralCategory;

/// English plural rule: 1 = "one", everything else = "other".
pub fn plural_en(n: f64) -> PluralCategory {
    if n == 1.0 {
        PluralCategory::One
    } else {
        PluralCategory::Other
    }
}

/// Arabic plural rule.
pub fn plural_ar(n: f64) -> PluralCategory {
    if n == 0.0 {
        PluralCategory::Zero
    } else if n == 1.0 {
        PluralCategory::One
    } else if n == 2.0 {
        PluralCategory::Two
    } else {
        let m = n as i64 % 100;
        if m >= 3 && m <= 10 {
            PluralCategory::Few
        } else if m >= 11 && m <= 99 {
            PluralCategory::Many
        } else {
            PluralCategory::Other
        }
    }
}

/// French plural rule: 0-1 = "one", 2+ = "other".
pub fn plural_fr(n: f64) -> PluralCategory {
    if n <= 1.0 {
        PluralCategory::One
    } else {
        PluralCategory::Other
    }
}

/// Russian/Polish plural rule.
pub fn plural_ru(n: f64) -> PluralCategory {
    let mod10 = n as i64 % 10;
    let mod100 = n as i64 % 100;
    if mod10 == 1 && mod100 != 11 {
        PluralCategory::One
    } else if mod10 >= 2 && mod10 <= 4 && !(mod100 >= 12 && mod100 <= 14) {
        PluralCategory::Few
    } else {
        PluralCategory::Many
    }
}

/// Japanese/Chinese/Korean: no plural forms.
pub fn plural_ja(_n: f64) -> PluralCategory {
    PluralCategory::Other
}

/// Number format configuration.
#[derive(Debug, Clone)]
pub struct NumberFormat {
    pub decimal: char,
    pub thousands: char,
    pub grouping: usize,
}

/// A locale definition.
#[derive(Debug, Clone)]
pub struct Locale {
    pub code: String,
    pub direction: TextDirection,
    pub numbers: NumberFormat,
    pub months: Vec<&'static str>,
    pub months_short: Vec<&'static str>,
    pub weekdays: Vec<&'static str>,
    pub weekdays_short: Vec<&'static str>,
    pub strings: HashMap<String, String>,
    pub plural_rule: PluralRuleFn,
}

/// Text direction.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TextDirection {
    Ltr,
    Rtl,
}

/// English locale.
pub fn en_locale() -> Locale {
    Locale {
        code: "en".to_string(),
        direction: TextDirection::Ltr,
        plural_rule: plural_en,
        numbers: NumberFormat {
            decimal: '.',
            thousands: ',',
            grouping: 3,
        },
        months: vec![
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
        ],
        months_short: vec![
            "Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov", "Dec",
        ],
        weekdays: vec![
            "Sunday",
            "Monday",
            "Tuesday",
            "Wednesday",
            "Thursday",
            "Friday",
            "Saturday",
        ],
        weekdays_short: vec!["Sun", "Mon", "Tue", "Wed", "Thu", "Fri", "Sat"],
        strings: HashMap::new(),
    }
}

static LOCALES: std::sync::Mutex<Vec<Locale>> = std::sync::Mutex::new(Vec::new());

fn ensure_default_locale() {
    let mut locales = LOCALES.lock().unwrap();
    if !locales.iter().any(|l| l.code == "en") {
        locales.push(en_locale());
    }
}

/// Register a locale for lookup by code.
pub fn register_locale(locale: Locale) {
    ensure_default_locale();
    let mut locales = LOCALES.lock().unwrap();
    locales.retain(|l| l.code != locale.code);
    locales.push(locale);
}

/// Retrieve a registered locale by code.
pub fn get_locale(code: &str) -> Option<Locale> {
    ensure_default_locale();
    let locales = LOCALES.lock().unwrap();
    locales.iter().find(|l| l.code == code).cloned()
}

/// List all registered locale codes.
pub fn get_registered_locales() -> Vec<String> {
    ensure_default_locale();
    let locales = LOCALES.lock().unwrap();
    locales.iter().map(|l| l.code.clone()).collect()
}

/// Format a number according to the locale's conventions.
pub fn format_number(n: f64, locale: &Locale) -> String {
    let abs = n.abs();
    let sign = if n < 0.0 { "-" } else { "" };
    let int_part = abs.floor() as u64;
    let frac_part = abs.fract();

    let int_str = int_part.to_string();
    let grouping = locale.numbers.grouping.max(1);
    let mut grouped = String::new();
    for (i, ch) in int_str.chars().rev().enumerate() {
        if i > 0 && i % grouping == 0 {
            grouped.push(locale.numbers.thousands);
        }
        grouped.push(ch);
    }
    let grouped: String = grouped.chars().rev().collect();

    if frac_part > 0.0 {
        let frac_str = format!("{:.10}", frac_part);
        let frac_digits = frac_str.trim_start_matches("0.").trim_end_matches('0');
        if frac_digits.is_empty() {
            format!("{}{}", sign, grouped)
        } else {
            format!(
                "{}{}{}{}",
                sign, grouped, locale.numbers.decimal, frac_digits
            )
        }
    } else {
        format!("{}{}", sign, grouped)
    }
}

/// Translate a key with optional parameter interpolation.
pub fn t(key: &str, locale: &Locale, params: Option<&HashMap<String, String>>) -> String {
    let mut text = locale
        .strings
        .get(key)
        .cloned()
        .unwrap_or_else(|| key.to_string());
    if let Some(p) = params {
        for (k, v) in p {
            text = text.replace(&format!("{{{}}}", k), v);
        }
    }
    text
}

/// Select the correct plural form for a number.
pub fn plural(
    key: &str,
    count: f64,
    locale: &Locale,
    strings: Option<&HashMap<String, String>>,
) -> String {
    let category = (locale.plural_rule)(count);
    let cat_str = match category {
        PluralCategory::Zero => "zero",
        PluralCategory::One => "one",
        PluralCategory::Two => "two",
        PluralCategory::Few => "few",
        PluralCategory::Many => "many",
        PluralCategory::Other => "other",
    };

    let lookup = strings.unwrap_or(&locale.strings);
    let specific = lookup.get(&format!("{}.{}", key, cat_str));
    let fallback = lookup.get(&format!("{}.other", key));
    let count_str = count.to_string();
    let template = specific.or(fallback).unwrap_or(&count_str);

    let mut result = template.clone();
    result = result.replace("{count}", &count.to_string());
    result
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_format_number() {
        let locale = en_locale();
        assert_eq!(format_number(1234567.0, &locale), "1,234,567");
    }

    #[test]
    fn test_t_translation() {
        let mut locale = en_locale();
        locale
            .strings
            .insert("greeting".to_string(), "Hello, {name}!".to_string());
        let mut params = HashMap::new();
        params.insert("name".to_string(), "World".to_string());
        assert_eq!(t("greeting", &locale, Some(&params)), "Hello, World!");
    }

    #[test]
    fn test_plural_en() {
        let locale = en_locale();
        let mut strings = HashMap::new();
        strings.insert("items.one".to_string(), "{count} item".to_string());
        strings.insert("items.other".to_string(), "{count} items".to_string());
        assert_eq!(plural("items", 1.0, &locale, Some(&strings)), "1 item");
        assert_eq!(plural("items", 5.0, &locale, Some(&strings)), "5 items");
    }

    #[test]
    fn test_register_and_get_locale() {
        let mut ja = en_locale();
        ja.code = "ja".to_string();
        ja.plural_rule = plural_ja;
        register_locale(ja);
        assert!(get_locale("ja").is_some());
    }
}
