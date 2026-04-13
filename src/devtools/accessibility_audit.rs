//! Live WCAG Accessibility Audit — real-time contrast checking on rendered output.

use crate::core::accessibility::contrast_ratio;
use crate::core::buffer::ScreenBuffer;
use crate::core::types::{Attr, Cell, DEFAULT_COLOR};
use std::collections::HashMap;

const DEFAULT_FG_HEX: &str = "#D4D4D4";
const DEFAULT_BG_HEX: &str = "#0A0A0A";

fn build_ansi_256_table() -> Vec<(u8, u8, u8)> {
    let mut table = Vec::with_capacity(256);

    let std: [(u8, u8, u8); 8] = [
        (0, 0, 0),
        (128, 0, 0),
        (0, 128, 0),
        (128, 128, 0),
        (0, 0, 128),
        (128, 0, 128),
        (0, 128, 128),
        (192, 192, 192),
    ];
    let bright: [(u8, u8, u8); 8] = [
        (128, 128, 128),
        (255, 0, 0),
        (0, 255, 0),
        (255, 255, 0),
        (0, 0, 255),
        (255, 0, 255),
        (0, 255, 255),
        (255, 255, 255),
    ];

    for c in &std {
        table.push(*c);
    }
    for c in &bright {
        table.push(*c);
    }

    let levels = [0, 95, 135, 175, 215, 255];
    for r in 0..6 {
        for g in 0..6 {
            for b in 0..6 {
                table.push((levels[r], levels[g], levels[b]));
            }
        }
    }

    for i in 0..24 {
        let v = (8 + i * 10) as u8;
        table.push((v, v, v));
    }

    table
}

static ANSI_256_TABLE: std::sync::OnceLock<Vec<(u8, u8, u8)>> = std::sync::OnceLock::new();

fn get_ansi_256_table() -> &'static Vec<(u8, u8, u8)> {
    ANSI_256_TABLE.get_or_init(build_ansi_256_table)
}

fn color_to_hex(color: i32, is_background: bool) -> String {
    if color == DEFAULT_COLOR {
        return if is_background {
            DEFAULT_BG_HEX.to_string()
        } else {
            DEFAULT_FG_HEX.to_string()
        };
    }
    if crate::core::types::is_rgb_color(color) {
        let r = crate::core::types::rgb_r(color);
        let g = crate::core::types::rgb_g(color);
        let b = crate::core::types::rgb_b(color);
        return format!("#{:02x}{:02x}{:02x}", r, g, b);
    }
    if color >= 0 && (color as usize) < get_ansi_256_table().len() {
        let (r, g, b) = get_ansi_256_table()[color as usize];
        return format!("#{:02x}{:02x}{:02x}", r, g, b);
    }
    if is_background {
        DEFAULT_BG_HEX.to_string()
    } else {
        DEFAULT_FG_HEX.to_string()
    }
}

#[derive(Debug, Clone, PartialEq)]
pub enum ViolationKind {
    ContrastAA,
    ContrastAAA,
    InvisibleText,
}

#[derive(Debug, Clone)]
pub struct AccessibilityViolation {
    pub x: usize,
    pub y: usize,
    pub kind: ViolationKind,
    pub contrast_ratio: f64,
    pub fg: String,
    pub bg: String,
    pub ch: char,
}

#[derive(Debug, Clone)]
pub struct AuditOptions {
    pub min_contrast: f64,
    pub show_overlay: bool,
    pub check_aaa: bool,
    pub scan_interval: u64,
}

impl Default for AuditOptions {
    fn default() -> Self {
        Self {
            min_contrast: 4.5,
            show_overlay: false,
            check_aaa: false,
            scan_interval: 10,
        }
    }
}

#[derive(Debug, Clone)]
pub struct UniqueViolation {
    pub fg: String,
    pub bg: String,
    pub ratio: f64,
    pub count: usize,
}

#[derive(Debug, Clone)]
pub struct AuditReport {
    pub total_cells: usize,
    pub text_cells: usize,
    pub aa_violations: usize,
    pub aaa_violations: usize,
    pub unique_violations: Vec<UniqueViolation>,
    pub score_aa: usize,
    pub score_aaa: usize,
}

impl Default for AuditReport {
    fn default() -> Self {
        Self {
            total_cells: 0,
            text_cells: 0,
            aa_violations: 0,
            aaa_violations: 0,
            unique_violations: Vec::new(),
            score_aa: 100,
            score_aaa: 100,
        }
    }
}

const VIOLATION_UNDERLINE_COLOR: i32 = 0x01FF_4040;
const SUMMARY_FG: i32 = 0x01D4_D4D4;
const SUMMARY_BG: i32 = 0x011C_1C1C;
const SUMMARY_LABEL_FG: i32 = 0x0182_AAFF;

pub struct AccessibilityAudit {
    min_contrast: f64,
    check_aaa: bool,
    scan_interval: u64,
    active: bool,
    frame_count: u64,
    violations: Vec<AccessibilityViolation>,
    report: AuditReport,
    contrast_cache: HashMap<String, f64>,
}

impl AccessibilityAudit {
    pub fn new(options: AuditOptions) -> Self {
        Self {
            min_contrast: options.min_contrast,
            check_aaa: options.check_aaa,
            scan_interval: options.scan_interval,
            active: options.show_overlay,
            frame_count: 0,
            violations: Vec::new(),
            report: AuditReport::default(),
            contrast_cache: HashMap::new(),
        }
    }

    pub fn toggle(&mut self) {
        self.active = !self.active;
        if self.active {
            self.frame_count = 0;
        }
    }

    pub fn is_active(&self) -> bool {
        self.active
    }

    pub fn get_report(&self) -> &AuditReport {
        &self.report
    }

    pub fn get_violations(&self) -> &[AccessibilityViolation] {
        &self.violations
    }

    fn cached_contrast_ratio(&mut self, fg_hex: &str, bg_hex: &str) -> f64 {
        let key = format!("{}|{}", fg_hex, bg_hex);
        if let Some(&ratio) = self.contrast_cache.get(&key) {
            return ratio;
        }
        let ratio = contrast_ratio(fg_hex, bg_hex);
        if self.contrast_cache.len() > 4096 {
            let entries: Vec<_> = self.contrast_cache.drain().collect();
            let half = entries.len() / 2;
            for (k, v) in entries.into_iter().skip(half) {
                self.contrast_cache.insert(k, v);
            }
        }
        self.contrast_cache.insert(key, ratio);
        ratio
    }

    fn scan_buffer(&mut self, buffer: &ScreenBuffer) {
        let w = buffer.width;
        let h = buffer.height;
        let total_cells = w * h;
        let mut text_cells = 0;
        let mut aa_fails = 0;
        let mut aaa_fails = 0;
        let mut new_violations = Vec::new();
        let mut pair_counts: HashMap<String, UniqueViolation> = HashMap::new();

        for y in 0..h {
            for x in 0..w {
                let ch = buffer.get_char(x, y);
                if ch == ' ' || ch == '\0' {
                    continue;
                }

                text_cells += 1;

                let fg_raw = buffer.get_fg(x, y);
                let bg_raw = buffer.get_bg(x, y);
                let fg_hex = color_to_hex(fg_raw, false);
                let bg_hex = color_to_hex(bg_raw, true);

                let ratio = self.cached_contrast_ratio(&fg_hex, &bg_hex);

                if ratio < 1.5 {
                    new_violations.push(AccessibilityViolation {
                        x,
                        y,
                        kind: ViolationKind::InvisibleText,
                        contrast_ratio: ratio,
                        fg: fg_hex.clone(),
                        bg: bg_hex.clone(),
                        ch,
                    });
                    aa_fails += 1;
                    aaa_fails += 1;
                    add_pair_count(&mut pair_counts, &fg_hex, &bg_hex, ratio);
                    continue;
                }

                if ratio < self.min_contrast {
                    new_violations.push(AccessibilityViolation {
                        x,
                        y,
                        kind: ViolationKind::ContrastAA,
                        contrast_ratio: ratio,
                        fg: fg_hex.clone(),
                        bg: bg_hex.clone(),
                        ch,
                    });
                    aa_fails += 1;
                    if ratio < 7.0 {
                        aaa_fails += 1;
                    }
                    add_pair_count(&mut pair_counts, &fg_hex, &bg_hex, ratio);
                    continue;
                }

                if self.check_aaa && ratio < 7.0 {
                    new_violations.push(AccessibilityViolation {
                        x,
                        y,
                        kind: ViolationKind::ContrastAAA,
                        contrast_ratio: ratio,
                        fg: fg_hex.clone(),
                        bg: bg_hex.clone(),
                        ch,
                    });
                    aaa_fails += 1;
                    add_pair_count(&mut pair_counts, &fg_hex, &bg_hex, ratio);
                }
            }
        }

        let mut unique_violations: Vec<UniqueViolation> = pair_counts.into_values().collect();
        unique_violations.sort_by(|a, b| b.count.cmp(&a.count));

        self.violations = new_violations;
        self.report = AuditReport {
            total_cells,
            text_cells,
            aa_violations: aa_fails,
            aaa_violations: aaa_fails,
            unique_violations,
            score_aa: if text_cells > 0 {
                (text_cells - aa_fails) * 100 / text_cells
            } else {
                100
            },
            score_aaa: if text_cells > 0 {
                (text_cells - aaa_fails) * 100 / text_cells
            } else {
                100
            },
        };
    }

    fn apply_overlay(&self, buffer: &mut ScreenBuffer) {
        for v in &self.violations {
            if v.x < buffer.width && v.y < buffer.height {
                let existing_attrs = buffer.get_attrs(v.x, v.y);
                let ch = buffer.get_char(v.x, v.y);
                let fg = buffer.get_fg(v.x, v.y);
                let bg = buffer.get_bg(v.x, v.y);
                let _ul = buffer.get_ul_color(v.x, v.y);
                let cell = Cell::new(
                    ch as u32,
                    fg,
                    bg,
                    existing_attrs | Attr::UNDERLINE,
                    VIOLATION_UNDERLINE_COLOR,
                );
                buffer.set_cell(v.x, v.y, &cell);
            }
        }

        if buffer.height == 0 {
            return;
        }
        let y = buffer.height - 1;

        let unique_count = self.report.unique_violations.len();
        let summary = format!(
            "[A11y Audit] Score: {}% AA | {} violations | {} unique color pairs | Toggle: F11",
            self.report.score_aa, self.report.aa_violations, unique_count
        );

        buffer.fill(
            0,
            y as isize,
            buffer.width,
            1,
            ' ',
            SUMMARY_FG,
            SUMMARY_BG,
            Attr::NONE,
            DEFAULT_COLOR,
        );

        let label = "[A11y Audit]";
        buffer.write_string(
            0,
            y as isize,
            label,
            SUMMARY_LABEL_FG,
            SUMMARY_BG,
            Attr::BOLD,
            buffer.width,
            DEFAULT_COLOR,
        );

        let rest = &summary[label.len()..];
        buffer.write_string(
            label.len() as isize,
            y as isize,
            rest,
            SUMMARY_FG,
            SUMMARY_BG,
            Attr::NONE,
            buffer.width,
            DEFAULT_COLOR,
        );
    }

    pub fn on_paint(&mut self, buffer: &mut ScreenBuffer) {
        if !self.active {
            return;
        }
        self.frame_count += 1;

        if self.frame_count % self.scan_interval.max(1) == 1 {
            self.scan_buffer(buffer);
        }

        self.apply_overlay(buffer);
    }
}

fn add_pair_count(map: &mut HashMap<String, UniqueViolation>, fg: &str, bg: &str, ratio: f64) {
    let key = format!("{}|{}", fg, bg);
    let entry = map.entry(key).or_insert_with(|| UniqueViolation {
        fg: fg.to_string(),
        bg: bg.to_string(),
        ratio: (ratio * 100.0).round() / 100.0,
        count: 0,
    });
    entry.count += 1;
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_audit_creation() {
        let audit = AccessibilityAudit::new(AuditOptions::default());
        assert!(!audit.is_active());
    }

    #[test]
    fn test_audit_toggle() {
        let mut audit = AccessibilityAudit::new(AuditOptions {
            show_overlay: false,
            ..Default::default()
        });
        audit.toggle();
        assert!(audit.is_active());
        audit.toggle();
        assert!(!audit.is_active());
    }

    #[test]
    fn test_audit_scan() {
        let mut audit = AccessibilityAudit::new(AuditOptions {
            show_overlay: true,
            ..Default::default()
        });
        let mut buf = ScreenBuffer::new(80, 24);
        let cell = Cell::new('X' as u32, DEFAULT_COLOR, DEFAULT_COLOR, 0, DEFAULT_COLOR);
        buf.set_cell(0, 0, &cell);
        audit.on_paint(&mut buf);
        assert!(audit.get_report().total_cells > 0);
    }

    #[test]
    fn test_color_to_hex_default() {
        let fg = color_to_hex(DEFAULT_COLOR, false);
        assert_eq!(fg, DEFAULT_FG_HEX);
        let bg = color_to_hex(DEFAULT_COLOR, true);
        assert_eq!(bg, DEFAULT_BG_HEX);
    }

    #[test]
    fn test_color_to_hex_rgb() {
        let color = crate::core::types::rgb(0xFF, 0x00, 0x00);
        let hex = color_to_hex(color, false);
        assert_eq!(hex, "#ff0000");
    }

    #[test]
    fn test_color_to_hex_ansi() {
        let hex = color_to_hex(1, false);
        assert!(hex.starts_with('#'));
    }

    #[test]
    fn test_audit_report_default() {
        let report = AuditReport::default();
        assert_eq!(report.score_aa, 100);
        assert_eq!(report.score_aaa, 100);
    }
}
