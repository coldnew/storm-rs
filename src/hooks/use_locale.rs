//! useLocale hook.

/// Locale hook for internationalization.
pub struct LocaleHook {
    pub locale: String,
}

impl LocaleHook {
    pub fn new() -> Self {
        Self {
            locale: "en".to_string(),
        }
    }

    pub fn set_locale(&mut self, locale: &str) {
        self.locale = locale.to_string();
    }

    pub fn format_number(&self, n: f64) -> String {
        match self.locale.as_str() {
            "de" | "fr" => {
                let s = format!("{:.2}", n);
                s.replace('.', ",")
            }
            _ => {
                let abs = n.abs();
                let sign = if n < 0.0 { "-" } else { "" };
                let int_part = abs.floor() as u64;
                let frac_part = abs.fract();
                let int_str = int_part.to_string();
                let mut grouped = String::new();
                for (i, ch) in int_str.chars().rev().enumerate() {
                    if i > 0 && i % 3 == 0 {
                        grouped.push(',');
                    }
                    grouped.push(ch);
                }
                let grouped: String = grouped.chars().rev().collect();
                if frac_part > 0.0 {
                    let frac_str = format!("{:.2}", frac_part);
                    let frac_digits = frac_str.trim_start_matches('0').trim_start_matches('.');
                    format!("{}{}.{}", sign, grouped, frac_digits)
                } else {
                    format!("{}{}", sign, grouped)
                }
            }
        }
    }
}

impl Default for LocaleHook {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_locale_en_format() {
        let hook = LocaleHook::new();
        let formatted = hook.format_number(1234567.89);
        assert!(formatted.contains("1,234,567"));
    }

    #[test]
    fn test_locale_de_format() {
        let mut hook = LocaleHook::new();
        hook.set_locale("de");
        let formatted = hook.format_number(1234.5);
        assert!(formatted.contains(','));
    }
}
