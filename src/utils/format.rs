//! Formatting utility functions.

/// Format a number with comma separators.
pub fn fmt_number(n: i64) -> String {
    let s = n.to_string();
    let is_negative = s.starts_with('-');
    let digits = if is_negative { &s[1..] } else { &s };
    let formatted: String = digits
        .chars()
        .rev()
        .enumerate()
        .flat_map(|(i, c)| {
            if i > 0 && i % 3 == 0 { Some(',') } else { None }
                .into_iter()
                .chain(std::iter::once(c))
        })
        .collect();

    if is_negative {
        format!("-{}", formatted.chars().rev().collect::<String>())
    } else {
        formatted.chars().rev().collect()
    }
}

/// Format a duration in milliseconds to human-readable string.
pub fn fmt_duration(ms: f64) -> String {
    if ms < 1.0 {
        format!("{:.0}μs", ms * 1000.0)
    } else if ms < 1000.0 {
        format!("{:.1}ms", ms)
    } else if ms < 60_000.0 {
        format!("{:.2}s", ms / 1000.0)
    } else if ms < 3_600_000.0 {
        let mins = (ms / 60_000.0).floor() as u64;
        let secs = ((ms % 60_000.0) / 1000.0).round() as u64;
        format!("{}m {}s", mins, secs)
    } else {
        let hours = (ms / 3_600_000.0).floor() as u64;
        let mins = ((ms % 3_600_000.0) / 60_000.0).floor() as u64;
        format!("{}h {}m", hours, mins)
    }
}

/// Format bytes to human-readable string.
pub fn fmt_bytes(bytes: u64) -> String {
    if bytes < 1024 {
        format!("{} B", bytes)
    } else if bytes < 1024 * 1024 {
        format!("{:.1} KB", bytes as f64 / 1024.0)
    } else if bytes < 1024 * 1024 * 1024 {
        format!("{:.1} MB", bytes as f64 / (1024.0 * 1024.0))
    } else if bytes < 1024 * 1024 * 1024 * 1024 {
        format!("{:.2} GB", bytes as f64 / (1024.0 * 1024.0 * 1024.0))
    } else {
        format!(
            "{:.2} TB",
            bytes as f64 / (1024.0 * 1024.0 * 1024.0 * 1024.0)
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_fmt_number() {
        assert_eq!(fmt_number(1234), "1,234");
        assert_eq!(fmt_number(1234567), "1,234,567");
        assert_eq!(fmt_number(42), "42");
        assert_eq!(fmt_number(-1234), "-1,234");
    }

    #[test]
    fn test_fmt_duration() {
        assert!(fmt_duration(0.5).contains("μs"));
        assert!(fmt_duration(500.0).contains("ms"));
        assert!(fmt_duration(5000.0).contains("s"));
        assert!(fmt_duration(120000.0).contains("m"));
    }

    #[test]
    fn test_fmt_bytes() {
        assert_eq!(fmt_bytes(512), "512 B");
        assert_eq!(fmt_bytes(1024), "1.0 KB");
        assert_eq!(fmt_bytes(1048576), "1.0 MB");
        assert_eq!(fmt_bytes(1073741824), "1.00 GB");
    }
}
