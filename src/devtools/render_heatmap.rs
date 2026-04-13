//! Render Diff Heatmap — visualizes which cells changed between frames.

use crate::core::buffer::ScreenBuffer;
use crate::core::types::{Attr, Cell, DEFAULT_COLOR};

#[derive(Debug, Clone)]
pub struct HeatmapOptions {
    pub cooldown_frames: u16,
    pub opacity: f64,
}

impl Default for HeatmapOptions {
    fn default() -> Self {
        Self {
            cooldown_frames: 15,
            opacity: 0.5,
        }
    }
}

#[derive(Debug, Clone, Default)]
pub struct HeatmapStats {
    pub total: usize,
    pub hot: usize,
    pub warm: usize,
    pub cool: usize,
    pub stable: usize,
}

const HOT_COLOR: i32 = 0x01FF_4444;
const WARM_COLOR: i32 = 0x01FF_8800;
const COOLING_COLOR: i32 = 0x01FF_CC00;
const COOL_COLOR: i32 = 0x0133_4466;
const LEGEND_BG: i32 = 0x011C_1C1C;
const LEGEND_FG: i32 = 0x01D4_D4D4;
const LEGEND_DIM_FG: i32 = 0x0180_8080;

fn blend_color(original: i32, overlay: i32, opacity: f64) -> i32 {
    let (o_r, o_g, o_b) = if original < 0x01000000 {
        (0u32, 0u32, 0u32)
    } else {
        (
            ((original >> 16) & 0xff) as u32,
            ((original >> 8) & 0xff) as u32,
            (original & 0xff) as u32,
        )
    };

    let h_r = ((overlay >> 16) & 0xff) as u32;
    let h_g = ((overlay >> 8) & 0xff) as u32;
    let h_b = (overlay & 0xff) as u32;

    let r = ((o_r as f64 * (1.0 - opacity) + h_r as f64 * opacity).round()) as u32;
    let g = ((o_g as f64 * (1.0 - opacity) + h_g as f64 * opacity).round()) as u32;
    let b = ((o_b as f64 * (1.0 - opacity) + h_b as f64 * opacity).round()) as u32;

    0x01000000i32 | ((r << 16) as i32) | ((g << 8) as i32) | (b as i32)
}

pub struct RenderHeatmap {
    visible: bool,
    frame_counter: u16,
    cooldown_frames: u16,
    opacity: f64,
    last_changed: Vec<u16>,
    prev_chars: Vec<char>,
    prev_fgs: Vec<i32>,
    prev_bgs: Vec<i32>,
    prev_attrs: Vec<u8>,
    prev_ul_colors: Vec<i32>,
    tracked_width: usize,
    tracked_height: usize,
}

impl RenderHeatmap {
    pub fn new(options: HeatmapOptions) -> Self {
        let opacity = options.opacity.clamp(0.0, 1.0);
        Self {
            visible: false,
            frame_counter: 0,
            cooldown_frames: options.cooldown_frames,
            opacity,
            last_changed: Vec::new(),
            prev_chars: Vec::new(),
            prev_fgs: Vec::new(),
            prev_bgs: Vec::new(),
            prev_attrs: Vec::new(),
            prev_ul_colors: Vec::new(),
            tracked_width: 0,
            tracked_height: 0,
        }
    }

    fn allocate(&mut self, width: usize, height: usize) {
        let size = width * height;
        self.last_changed = vec![0; size];
        self.prev_chars = vec![' '; size];
        self.prev_fgs = vec![DEFAULT_COLOR; size];
        self.prev_bgs = vec![DEFAULT_COLOR; size];
        self.prev_attrs = vec![0; size];
        self.prev_ul_colors = vec![DEFAULT_COLOR; size];
        self.tracked_width = width;
        self.tracked_height = height;
    }

    pub fn toggle(&mut self) {
        self.visible = !self.visible;
    }

    pub fn is_visible(&self) -> bool {
        self.visible
    }

    pub fn get_stats(&self) -> HeatmapStats {
        if self.last_changed.is_empty() {
            return HeatmapStats::default();
        }
        let size = self.tracked_width * self.tracked_height;
        let mut hot = 0;
        let mut warm = 0;
        let mut cool = 0;
        let mut stable = 0;

        for i in 0..size {
            let age = self.frame_counter.wrapping_sub(self.last_changed[i]);
            if age == 0 {
                hot += 1;
            } else if age <= 3 {
                warm += 1;
            } else if age <= self.cooldown_frames {
                cool += 1;
            } else {
                stable += 1;
            }
        }

        HeatmapStats {
            total: size,
            hot,
            warm,
            cool,
            stable,
        }
    }

    pub fn reset(&mut self) {
        self.last_changed.clear();
        self.prev_chars.clear();
        self.prev_fgs.clear();
        self.prev_bgs.clear();
        self.prev_attrs.clear();
        self.prev_ul_colors.clear();
        self.tracked_width = 0;
        self.tracked_height = 0;
        self.frame_counter = 0;
    }

    pub fn on_paint(&mut self, buffer: &mut ScreenBuffer) {
        if self.tracked_width != buffer.width || self.tracked_height != buffer.height {
            self.allocate(buffer.width, buffer.height);
            self.frame_counter = 0;
        }

        let _size = buffer.width * buffer.height;
        self.frame_counter = self.frame_counter.wrapping_add(1);
        if self.frame_counter > 60000 {
            let shift = self.frame_counter - 1000;
            for val in &mut self.last_changed {
                *val = if *val > shift { *val - shift } else { 0 };
            }
            self.frame_counter = 1000;
        }

        for y in 0..buffer.height {
            for x in 0..buffer.width {
                let i = y * buffer.width + x;
                let ch = buffer.get_char(x, y);
                let fg = buffer.get_fg(x, y);
                let bg = buffer.get_bg(x, y);
                let at = buffer.get_attrs(x, y);
                let ul = buffer.get_ul_color(x, y);

                if ch != self.prev_chars[i]
                    || fg != self.prev_fgs[i]
                    || bg != self.prev_bgs[i]
                    || at != self.prev_attrs[i]
                    || ul != self.prev_ul_colors[i]
                {
                    self.last_changed[i] = self.frame_counter;
                }

                self.prev_chars[i] = ch;
                self.prev_fgs[i] = fg;
                self.prev_bgs[i] = bg;
                self.prev_attrs[i] = at;
                self.prev_ul_colors[i] = ul;
            }
        }

        if self.visible {
            for y in 0..buffer.height {
                for x in 0..buffer.width {
                    let i = y * buffer.width + x;
                    let age = self.frame_counter.wrapping_sub(self.last_changed[i]);

                    let overlay_color = if age == 0 {
                        Some(HOT_COLOR)
                    } else if age <= 3 {
                        Some(WARM_COLOR)
                    } else if age <= 8 {
                        Some(COOLING_COLOR)
                    } else if age <= self.cooldown_frames {
                        Some(COOL_COLOR)
                    } else {
                        None
                    };

                    if let Some(oc) = overlay_color {
                        let original_bg = buffer.get_bg(x, y);
                        let blended = blend_color(original_bg, oc, self.opacity);
                        let ch = buffer.get_char(x, y);
                        let fg = buffer.get_fg(x, y);
                        let at = buffer.get_attrs(x, y);
                        let ul = buffer.get_ul_color(x, y);
                        let cell = Cell::new(ch as u32, fg, blended, at, ul);
                        buffer.set_cell(x, y, &cell);
                    }
                }
            }

            if buffer.height > 0 {
                let legend_y = buffer.height - 1;
                let legend_parts: &[(&str, i32)] = &[
                    ("[Heatmap] ", LEGEND_DIM_FG),
                    ("\u{2B24}", HOT_COLOR),
                    (" hot  ", LEGEND_FG),
                    ("\u{2B24}", WARM_COLOR),
                    (" warm  ", LEGEND_FG),
                    ("\u{2B24}", COOLING_COLOR),
                    (" cool  ", LEGEND_FG),
                    ("\u{2B24}", COOL_COLOR),
                    (" stable", LEGEND_FG),
                ];

                let total_len: usize = legend_parts.iter().map(|(t, _)| t.len()).sum();
                let legend_start_x = buffer.width.saturating_sub(total_len + 1);

                let mut cx = legend_start_x as isize;
                for (text, fg) in legend_parts {
                    for ch in text.chars() {
                        if cx >= 0 && (cx as usize) < buffer.width {
                            let cell =
                                Cell::new(ch as u32, *fg, LEGEND_BG, Attr::NONE, DEFAULT_COLOR);
                            buffer.set_cell(cx as usize, legend_y, &cell);
                        }
                        cx += 1;
                    }
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_heatmap_creation() {
        let hm = RenderHeatmap::new(HeatmapOptions::default());
        assert!(!hm.is_visible());
    }

    #[test]
    fn test_heatmap_toggle() {
        let mut hm = RenderHeatmap::new(HeatmapOptions::default());
        hm.toggle();
        assert!(hm.is_visible());
        hm.toggle();
        assert!(!hm.is_visible());
    }

    #[test]
    fn test_heatmap_on_paint() {
        let mut hm = RenderHeatmap::new(HeatmapOptions::default());
        let mut buf = ScreenBuffer::new(80, 24);
        hm.on_paint(&mut buf);
        let stats = hm.get_stats();
        assert!(stats.total > 0);
    }

    #[test]
    fn test_heatmap_detect_changes() {
        let mut hm = RenderHeatmap::new(HeatmapOptions::default());
        let mut buf = ScreenBuffer::new(10, 1);
        hm.on_paint(&mut buf);

        let cell = Cell::new('X' as u32, 0, 0, 0, DEFAULT_COLOR);
        buf.set_cell(0, 0, &cell);
        hm.on_paint(&mut buf);

        let stats = hm.get_stats();
        assert!(stats.hot > 0);
    }

    #[test]
    fn test_heatmap_reset() {
        let mut hm = RenderHeatmap::new(HeatmapOptions::default());
        let mut buf = ScreenBuffer::new(10, 1);
        hm.on_paint(&mut buf);
        hm.reset();
        let stats = hm.get_stats();
        assert_eq!(stats.total, 0);
    }

    #[test]
    fn test_blend_color() {
        let black = 0x01000000;
        let red = 0x01FF0000;
        let result = blend_color(black, red, 0.5);
        let r = ((result >> 16) & 0xff) as u32;
        assert!(r > 100);
    }

    #[test]
    fn test_heatmap_options_default() {
        let opts = HeatmapOptions::default();
        assert_eq!(opts.cooldown_frames, 15);
        assert!((opts.opacity - 0.5).abs() < 0.001);
    }
}
