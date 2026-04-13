//! Chart helper utilities for data visualization.

pub fn normalize_data(data: &[f64]) -> Vec<f64> {
    if data.is_empty() {
        return Vec::new();
    }
    let min = data.iter().cloned().fold(f64::INFINITY, f64::min);
    let max = data.iter().cloned().fold(f64::NEG_INFINITY, f64::max);
    let range = if max - min == 0.0 { 1.0 } else { max - min };
    data.iter().map(|v| (v - min) / range).collect()
}

pub fn compute_data_bounds(data: &[f64]) -> (f64, f64) {
    if data.is_empty() {
        return (0.0, 1.0);
    }
    let min = data.iter().cloned().fold(f64::INFINITY, f64::min);
    let max = data.iter().cloned().fold(f64::NEG_INFINITY, f64::max);
    (min, max)
}

pub fn map_to_range(value: f64, from_min: f64, from_max: f64, to_min: f64, to_max: f64) -> f64 {
    let from_range = from_max - from_min;
    if from_range == 0.0 {
        return (to_min + to_max) / 2.0;
    }
    to_min + (value - from_min) / from_range * (to_max - to_min)
}

pub fn lerp_color(a: &str, b: &str, t: f64) -> String {
    let t = t.clamp(0.0, 1.0);
    let parse = |hex: &str| -> (u8, u8, u8) {
        let hex = hex.trim_start_matches('#');
        if hex.len() >= 6 {
            (
                u8::from_str_radix(&hex[0..2], 16).unwrap_or(0),
                u8::from_str_radix(&hex[2..4], 16).unwrap_or(0),
                u8::from_str_radix(&hex[4..6], 16).unwrap_or(0),
            )
        } else {
            (0, 0, 0)
        }
    };
    let (ar, ag, ab) = parse(a);
    let (br, bg, bb) = parse(b);
    let r = (ar as f64 + (br as f64 - ar as f64) * t).round() as u8;
    let g = (ag as f64 + (bg as f64 - ag as f64) * t).round() as u8;
    let b = (ab as f64 + (bb as f64 - ab as f64) * t).round() as u8;
    format!("#{:02X}{:02X}{:02X}", r, g, b)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_normalize_empty() {
        assert!(normalize_data(&[]).is_empty());
    }

    #[test]
    fn test_normalize_basic() {
        let result = normalize_data(&[0.0, 5.0, 10.0]);
        assert!((result[0] - 0.0).abs() < 1e-6);
        assert!((result[2] - 1.0).abs() < 1e-6);
    }

    #[test]
    fn test_compute_bounds() {
        let (min, max) = compute_data_bounds(&[3.0, 1.0, 7.0]);
        assert!((min - 1.0).abs() < 1e-6);
        assert!((max - 7.0).abs() < 1e-6);
    }

    #[test]
    fn test_map_to_range() {
        let result = map_to_range(5.0, 0.0, 10.0, 0.0, 100.0);
        assert!((result - 50.0).abs() < 1e-6);
    }

    #[test]
    fn test_lerp_color() {
        let result = lerp_color("#000000", "#FFFFFF", 0.5);
        assert_eq!(result, "#808080");
    }
}
