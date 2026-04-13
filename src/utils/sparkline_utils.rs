//! Sparkline utility functions (distinct from the Sparkline component).

pub const SPARK_CHARS: [&str; 8] = [
    "\u{2581}", "\u{2582}", "\u{2583}", "\u{2584}", "\u{2585}", "\u{2586}", "\u{2587}", "\u{2588}",
];

/// Render an array of numbers as a mini sparkline string using block characters.
pub fn mini_sparkline(data: &[f64]) -> String {
    if data.is_empty() {
        return String::new();
    }
    let min = data.iter().cloned().fold(f64::INFINITY, f64::min);
    let max = data.iter().cloned().fold(f64::NEG_INFINITY, f64::max);
    let range = if max - min == 0.0 { 1.0 } else { max - min };
    data.iter()
        .map(|v| {
            let idx = ((v - min) / range * (SPARK_CHARS.len() - 1) as f64)
                .floor()
                .min((SPARK_CHARS.len() - 1) as f64) as usize;
            SPARK_CHARS[idx]
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_mini_sparkline_empty() {
        assert_eq!(mini_sparkline(&[]), "");
    }

    #[test]
    fn test_mini_sparkline_basic() {
        let result = mini_sparkline(&[1.0, 5.0, 10.0]);
        assert!(!result.is_empty());
        assert_eq!(result.chars().count(), 3);
    }

    #[test]
    fn test_mini_sparkline_flat() {
        let result = mini_sparkline(&[5.0, 5.0, 5.0]);
        assert!(!result.is_empty());
    }
}
