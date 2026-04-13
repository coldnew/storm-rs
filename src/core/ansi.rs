//! ANSI escape sequence generation and color depth management.

use crate::core::types::{is_rgb_color, rgb_b, rgb_g, rgb_r, DEFAULT_COLOR};
use lru::LruCache;
use std::num::NonZeroUsize;
use std::sync::atomic::{AtomicU8, Ordering};
use std::sync::LazyLock;
use std::sync::Mutex;

pub const ESC: &str = "\x1b";
pub const CSI: &str = "\x1b[";

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum ColorDepth {
    #[default]
    Truecolor,
    Color256,
    Color16,
    Basic,
}

static COLOR_DEPTH: AtomicU8 = AtomicU8::new(0);

pub fn set_color_depth(depth: ColorDepth) {
    COLOR_DEPTH.store(depth as u8, Ordering::SeqCst);
}

pub fn get_color_depth() -> ColorDepth {
    match COLOR_DEPTH.load(Ordering::SeqCst) {
        0 => ColorDepth::Truecolor,
        1 => ColorDepth::Color256,
        2 => ColorDepth::Color16,
        _ => ColorDepth::Basic,
    }
}

const ANSI_16_RGB: &[(u8, u8, u8)] = &[
    (0, 0, 0),
    (170, 0, 0),
    (0, 170, 0),
    (170, 170, 0),
    (0, 0, 170),
    (170, 0, 170),
    (0, 170, 170),
    (170, 170, 170),
    (85, 85, 85),
    (255, 85, 85),
    (85, 255, 85),
    (255, 255, 85),
    (85, 85, 255),
    (255, 85, 255),
    (85, 255, 255),
    (255, 255, 255),
];

pub fn rgb_to_256(r: u8, g: u8, b: u8) -> u8 {
    let ri = if r < 48 {
        0
    } else if r < 115 {
        1
    } else {
        ((r as i32 - 35).max(0) / 40).min(5) as u8
    };
    let gi = if g < 48 {
        0
    } else if g < 115 {
        1
    } else {
        ((g as i32 - 35).max(0) / 40).min(5) as u8
    };
    let bi = if b < 48 {
        0
    } else if b < 115 {
        1
    } else {
        ((b as i32 - 35).max(0) / 40).min(5) as u8
    };
    let cube_idx = 16 + 36 * ri + 6 * gi + bi;
    let cube_r = if ri == 0 { 0 } else { 55 + ri * 40 };
    let cube_g = if gi == 0 { 0 } else { 55 + gi * 40 };
    let cube_b = if bi == 0 { 0 } else { 55 + bi * 40 };
    let cube_dist = (r as i32 - cube_r as i32).pow(2)
        + (g as i32 - cube_g as i32).pow(2)
        + (b as i32 - cube_b as i32).pow(2);
    let gray = ((r as i32 * 299 + g as i32 * 587 + b as i32 * 114) / 1000 - 8) / 10;
    let gray_idx = gray.max(0).min(23) as u8;
    let gray_val = 8 + gray_idx * 10;
    let gray_dist = (r as i32 - gray_val as i32).pow(2)
        + (g as i32 - gray_val as i32).pow(2)
        + (b as i32 - gray_val as i32).pow(2);
    if gray_dist < cube_dist {
        232 + gray_idx
    } else {
        cube_idx
    }
}

pub fn rgb_to_16(r: u8, g: u8, b: u8) -> u8 {
    let mut best_idx = 0u8;
    let mut best_dist = i64::MAX;
    for (i, &(cr, cg, cb)) in ANSI_16_RGB.iter().enumerate() {
        let dist = (r as i64 - cr as i64).pow(2)
            + (g as i64 - cg as i64).pow(2)
            + (b as i64 - cb as i64).pow(2);
        if dist < best_dist {
            best_dist = dist;
            best_idx = i as u8;
        }
    }
    best_idx
}

pub fn cursor_to(row: usize, col: usize) -> String {
    format!("\x1b[{};{}H", row + 1, col + 1)
}

pub fn cursor_up(n: usize) -> String {
    if n > 0 {
        format!("\x1b[{}A", n)
    } else {
        String::new()
    }
}

pub fn cursor_down(n: usize) -> String {
    if n > 0 {
        format!("\x1b[{}B", n)
    } else {
        String::new()
    }
}

pub fn cursor_forward(n: usize) -> String {
    if n > 0 {
        format!("\x1b[{}C", n)
    } else {
        String::new()
    }
}

pub fn cursor_back(n: usize) -> String {
    if n > 0 {
        format!("\x1b[{}D", n)
    } else {
        String::new()
    }
}

pub const CURSOR_HIDE: &str = "\x1b[?25l";
pub const SYNC_START: &str = "\x1b[?2026h";
pub const SYNC_END: &str = "\x1b[?2026l";
pub const CURSOR_SHOW: &str = "\x1b[?25h";
pub const CURSOR_SAVE: &str = "\x1b7";
pub const CURSOR_RESTORE: &str = "\x1b8";
pub const CLEAR_SCREEN: &str = "\x1b[2J";
pub const CLEAR_LINE: &str = "\x1b[2K";
pub const CLEAR_LINE_RIGHT: &str = "\x1b[0K";
pub const CLEAR_LINE_LEFT: &str = "\x1b[1K";
pub const CLEAR_DOWN: &str = "\x1b[J";
pub const ALT_SCREEN_ENTER: &str = "\x1b[?1049h";
pub const ALT_SCREEN_EXIT: &str = "\x1b[?1049l";

pub fn set_scroll_region(top: usize, bottom: usize) -> String {
    format!("\x1b[{};{}r", top + 1, bottom + 1)
}

pub const RESET_SCROLL_REGION: &str = "\x1b[r";
pub const SCROLL_UP: &str = "\x1bD";
pub const SCROLL_DOWN: &str = "\x1bM";

pub fn scroll_up_n(n: usize) -> String {
    if n > 0 {
        format!("\x1b[{}S", n)
    } else {
        String::new()
    }
}

pub fn scroll_down_n(n: usize) -> String {
    if n > 0 {
        format!("\x1b[{}T", n)
    } else {
        String::new()
    }
}

pub const MOUSE_ENABLE: &str = "\x1b[?1002h\x1b[?1006h";
pub const MOUSE_DISABLE: &str = "\x1b[?1002l\x1b[?1006l";
pub const MOUSE_ENABLE_ALL: &str = "\x1b[?1003h\x1b[?1006h";
pub const MOUSE_DISABLE_ALL: &str = "\x1b[?1003l\x1b[?1006l";
pub const FOCUS_ENABLE: &str = "\x1b[?1004h";
pub const FOCUS_DISABLE: &str = "\x1b[?1004l";
pub const FOCUS_IN: &str = "\x1b[I";
pub const FOCUS_OUT: &str = "\x1b[O";
pub const BRACKETED_PASTE_ENABLE: &str = "\x1b[?2004h";
pub const BRACKETED_PASTE_DISABLE: &str = "\x1b[?2004l";
pub const PASTE_START: &str = "\x1b[200~";
pub const PASTE_END: &str = "\x1b[201~";
pub const RESET: &str = "\x1b[0m";

static FG_CACHE: LazyLock<Mutex<LruCache<String, String>>> =
    LazyLock::new(|| Mutex::new(LruCache::new(NonZeroUsize::new(512).unwrap())));
static BG_CACHE: LazyLock<Mutex<LruCache<String, String>>> =
    LazyLock::new(|| Mutex::new(LruCache::new(NonZeroUsize::new(512).unwrap())));
static FULL_SGR_CACHE: LazyLock<Mutex<LruCache<String, String>>> =
    LazyLock::new(|| Mutex::new(LruCache::new(NonZeroUsize::new(512).unwrap())));

pub fn fg_color(c: i32) -> String {
    let key = format!("{},{}", get_color_depth() as u8, c);
    {
        let mut cache = FG_CACHE.lock().unwrap();
        if let Some(v) = cache.get(&key) {
            return v.clone();
        }
    }
    let result = _fg_color_inner(c);
    {
        let mut cache = FG_CACHE.lock().unwrap();
        cache.put(key, result.clone());
    }
    result
}

fn _color_inner(
    c: i32,
    dflt: &str,
    base8: u8,
    bright8: u8,
    idx_prefix: &str,
    rgb_prefix: &str,
) -> String {
    if c == DEFAULT_COLOR {
        return format!("\x1b[{}m", dflt);
    }
    let depth = get_color_depth();
    if depth == ColorDepth::Basic {
        return String::new();
    }
    if !is_rgb_color(c) {
        if depth == ColorDepth::Color16 {
            let idx = if c < 8 {
                c as u8
            } else if c < 16 {
                rgb_to_16_from_palette256(c as u8)
            } else {
                c as u8
            };
            if idx < 8 {
                return format!("\x1b[{}m", base8 + idx);
            }
            return format!("\x1b[{}m", bright8 + idx - 8);
        }
        if c < 8 {
            return format!("\x1b[{}m", base8 + c as u8);
        }
        if c < 16 {
            return format!("\x1b[{}m", bright8 + (c as u8 - 8));
        }
        return format!("\x1b[{}{}m", idx_prefix, c);
    }
    let (r, g, b) = (rgb_r(c), rgb_g(c), rgb_b(c));
    if depth == ColorDepth::Color16 {
        let i = rgb_to_16(r, g, b);
        if i < 8 {
            return format!("\x1b[{}m", base8 + i);
        }
        return format!("\x1b[{}m", bright8 + i - 8);
    }
    if depth == ColorDepth::Color256 {
        return format!("\x1b[{}{}m", idx_prefix, rgb_to_256(r, g, b));
    }
    format!("\x1b[{}{};{};{}m", rgb_prefix, r, g, b)
}

fn _fg_color_inner(c: i32) -> String {
    _color_inner(c, "39", 30, 90, "38;5;", "38;2;")
}

pub fn bg_color(c: i32) -> String {
    let key = format!("{},{}", get_color_depth() as u8, c);
    {
        let mut cache = BG_CACHE.lock().unwrap();
        if let Some(v) = cache.get(&key) {
            return v.clone();
        }
    }
    let result = _bg_color_inner(c);
    {
        let mut cache = BG_CACHE.lock().unwrap();
        cache.put(key, result.clone());
    }
    result
}

fn _bg_color_inner(c: i32) -> String {
    _color_inner(c, "49", 40, 100, "48;5;", "48;2;")
}

fn rgb_to_16_from_palette256(idx: u8) -> u8 {
    if idx >= 16 && idx <= 231 {
        let v = idx - 16;
        let bi = v % 6;
        let gi = ((v - bi) / 6) % 6;
        let ri = ((v - bi - 6 * gi) / 36) % 6;
        let r = if ri == 0 { 0 } else { 55 + ri * 40 };
        let g = if gi == 0 { 0 } else { 55 + gi * 40 };
        let b = if bi == 0 { 0 } else { 55 + bi * 40 };
        return rgb_to_16(r, g, b);
    }
    if idx >= 232 {
        let gv = 8 + (idx - 232) * 10;
        return rgb_to_16(gv, gv, gv);
    }
    idx
}

pub fn sgr_attrs(attrs: u8) -> String {
    let mut out = String::new();
    if attrs & 0x01 != 0 {
        out.push_str("\x1b[1m");
    }
    if attrs & 0x02 != 0 {
        out.push_str("\x1b[2m");
    }
    if attrs & 0x04 != 0 {
        out.push_str("\x1b[3m");
    }
    if attrs & 0x08 != 0 {
        out.push_str("\x1b[4m");
    }
    if attrs & 0x10 != 0 {
        out.push_str("\x1b[5m");
    }
    if attrs & 0x20 != 0 {
        out.push_str("\x1b[7m");
    }
    if attrs & 0x40 != 0 {
        out.push_str("\x1b[8m");
    }
    if attrs & 0x80 != 0 {
        out.push_str("\x1b[9m");
    }
    out
}

pub fn full_sgr(fg: i32, bg: i32, attrs: u8, ul_color: i32) -> String {
    let depth = get_color_depth() as u8;
    let key = format!("{},{},{},{},{}", depth, fg, bg, attrs, ul_color);
    {
        let mut cache = FULL_SGR_CACHE.lock().unwrap();
        if let Some(v) = cache.get(&key) {
            return v.clone();
        }
    }
    let mut out = String::from(RESET);
    if attrs != 0 {
        out.push_str(&sgr_attrs(attrs));
    }
    if fg != DEFAULT_COLOR {
        out.push_str(&fg_color(fg));
    }
    if bg != DEFAULT_COLOR {
        out.push_str(&bg_color(bg));
    }
    if ul_color != DEFAULT_COLOR
        && is_rgb_color(ul_color)
        && get_color_depth() != ColorDepth::Basic
        && get_color_depth() != ColorDepth::Color16
    {
        let (r, g, b) = (rgb_r(ul_color), rgb_g(ul_color), rgb_b(ul_color));
        if get_color_depth() == ColorDepth::Color256 {
            out.push_str(&format!("\x1b[58;5;{}m", rgb_to_256(r, g, b)));
        } else {
            out.push_str(&format!("\x1b[58;2;{};{};{}m", r, g, b));
        }
    }
    {
        let mut cache = FULL_SGR_CACHE.lock().unwrap();
        cache.put(key, out.clone());
    }
    out
}

pub fn diff_sgr(
    prev_fg: i32,
    prev_bg: i32,
    prev_attrs: u8,
    next_fg: i32,
    next_bg: i32,
    next_attrs: u8,
) -> String {
    if prev_fg == next_fg && prev_bg == next_bg && prev_attrs == next_attrs {
        return String::new();
    }
    let removed = prev_attrs & !next_attrs;
    if removed != 0 {
        return full_sgr(next_fg, next_bg, next_attrs, DEFAULT_COLOR);
    }
    let mut out = String::new();
    let added = next_attrs & !prev_attrs;
    if added != 0 {
        out.push_str(&sgr_attrs(added));
    }
    if next_fg != prev_fg {
        out.push_str(&fg_color(next_fg));
    }
    if next_bg != prev_bg {
        out.push_str(&bg_color(next_bg));
    }
    out
}
