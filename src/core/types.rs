//! Core types for the Storm TUI cell-based rendering engine.
//!
//! Colors are encoded as `i32`:
//! - `-1`          = default (terminal default)
//! - `0..=255`     = ANSI 256-color palette
//! - `>= 0x0100_0000` = True color RGB (`0x01RR_GG_BB`)

use lru::LruCache;
use std::collections::HashMap;
use std::num::NonZeroUsize;
use std::sync::LazyLock;

pub const DEFAULT_COLOR: i32 = -1;
const RGB_FLAG: i32 = 0x0100_0000;

#[inline]
pub fn rgb(r: u8, g: u8, b: u8) -> i32 {
    RGB_FLAG | ((r as i32) << 16) | ((g as i32) << 8) | (b as i32)
}

#[inline]
pub fn is_rgb_color(c: i32) -> bool {
    c >= RGB_FLAG
}

#[inline]
pub fn rgb_r(c: i32) -> u8 {
    ((c >> 16) & 0xff) as u8
}

#[inline]
pub fn rgb_g(c: i32) -> u8 {
    ((c >> 8) & 0xff) as u8
}

#[inline]
pub fn rgb_b(c: i32) -> u8 {
    (c & 0xff) as u8
}

fn pack_rgb(r: u8, g: u8, b: u8) -> i32 {
    RGB_FLAG | ((r as i32) << 16) | ((g as i32) << 8) | (b as i32)
}

static NAMED_COLORS: LazyLock<HashMap<&'static str, i32>> = LazyLock::new(|| {
    let mut m = HashMap::new();
    m.insert("black", 0i32);
    m.insert("red", 1);
    m.insert("green", 2);
    m.insert("yellow", 3);
    m.insert("blue", 4);
    m.insert("magenta", 5);
    m.insert("cyan", 6);
    m.insert("white", 7);
    m.insert("blackBright", 8);
    m.insert("gray", 8);
    m.insert("grey", 8);
    m.insert("redBright", 9);
    m.insert("greenBright", 10);
    m.insert("yellowBright", 11);
    m.insert("blueBright", 12);
    m.insert("magentaBright", 13);
    m.insert("cyanBright", 14);
    m.insert("whiteBright", 15);
    m.insert("orange", pack_rgb(0xFF, 0xA5, 0x00));
    m.insert("purple", pack_rgb(0x80, 0x00, 0x80));
    m.insert("teal", pack_rgb(0x00, 0x80, 0x80));
    m.insert("pink", pack_rgb(0xFF, 0xC0, 0xCB));
    m.insert("brown", pack_rgb(0xA5, 0x2A, 0x2A));
    m.insert("gold", pack_rgb(0xFF, 0xD7, 0x00));
    m.insert("navy", pack_rgb(0x00, 0x00, 0x80));
    m.insert("olive", pack_rgb(0x80, 0x80, 0x00));
    m.insert("coral", pack_rgb(0xFF, 0x7F, 0x50));
    m.insert("salmon", pack_rgb(0xFA, 0x80, 0x72));
    m.insert("lime", pack_rgb(0x00, 0xFF, 0x00));
    m.insert("indigo", pack_rgb(0x4B, 0x00, 0x82));
    m.insert("violet", pack_rgb(0xEE, 0x82, 0xEE));
    m.insert("turquoise", pack_rgb(0x40, 0xE0, 0xD0));
    m.insert("maroon", pack_rgb(0x80, 0x00, 0x00));
    m.insert("aqua", pack_rgb(0x00, 0xFF, 0xFF));
    m.insert("silver", pack_rgb(0xC0, 0xC0, 0xC0));
    m
});

static PARSE_COLOR_CACHE: LazyLock<std::sync::Mutex<LruCache<String, i32>>> =
    LazyLock::new(|| std::sync::Mutex::new(LruCache::new(NonZeroUsize::new(512).unwrap())));

pub fn parse_color(input: impl Into<Option<String>>) -> i32 {
    let input = match input.into() {
        Some(s) => s,
        None => return DEFAULT_COLOR,
    };
    if input.is_empty() {
        return DEFAULT_COLOR;
    }
    {
        let mut cache = PARSE_COLOR_CACHE.lock().unwrap();
        if let Some(&c) = cache.get(&input) {
            return c;
        }
    }
    let result = _parse_color_inner(&input).unwrap_or(DEFAULT_COLOR);
    {
        let mut cache = PARSE_COLOR_CACHE.lock().unwrap();
        cache.put(input, result);
    }
    result
}

fn _parse_color_inner(input: &str) -> Option<i32> {
    if let Some(&c) = NAMED_COLORS.get(input) {
        return Some(c);
    }
    if input.starts_with('#') {
        let hex = &input[1..];
        let result = if hex.len() == 3 {
            let r = u8::from_str_radix(&hex[0..1].repeat(2), 16).ok()?;
            let g = u8::from_str_radix(&hex[1..2].repeat(2), 16).ok()?;
            let b = u8::from_str_radix(&hex[2..3].repeat(2), 16).ok()?;
            Some(pack_rgb(r, g, b))
        } else if hex.len() == 6 {
            let r = u8::from_str_radix(&hex[0..2], 16).ok()?;
            let g = u8::from_str_radix(&hex[2..4], 16).ok()?;
            let b = u8::from_str_radix(&hex[4..6], 16).ok()?;
            Some(pack_rgb(r, g, b))
        } else if hex.len() == 8 {
            let r = u8::from_str_radix(&hex[0..2], 16).ok()?;
            let g = u8::from_str_radix(&hex[2..4], 16).ok()?;
            let b = u8::from_str_radix(&hex[4..6], 16).ok()?;
            Some(pack_rgb(r, g, b))
        } else {
            None
        };
        return result;
    }
    if input.starts_with("rgb(") {
        let inner = input.strip_prefix("rgb(")?.strip_suffix(')')?;
        let parts: Vec<&str> = inner.split(',').map(|s| s.trim()).collect();
        if parts.len() == 3 {
            if let (Ok(r), Ok(g), Ok(b)) = (
                parts[0].parse::<u8>(),
                parts[1].parse::<u8>(),
                parts[2].parse::<u8>(),
            ) {
                return Some(pack_rgb(r, g, b));
            }
        }
    }
    Some(DEFAULT_COLOR)
}

/// Attribute bitmask flags for cell styling.
#[allow(non_snake_case)]
pub mod Attr {
    pub const NONE: u8 = 0;
    pub const BOLD: u8 = 1 << 0;
    pub const DIM: u8 = 1 << 1;
    pub const ITALIC: u8 = 1 << 2;
    pub const UNDERLINE: u8 = 1 << 3;
    pub const BLINK: u8 = 1 << 4;
    pub const INVERSE: u8 = 1 << 5;
    pub const HIDDEN: u8 = 1 << 6;
    pub const STRIKETHROUGH: u8 = 1 << 7;
}

/// A single terminal cell with character and styling.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Cell {
    pub char_code: u32,
    pub fg: i32,
    pub bg: i32,
    pub attrs: u8,
    pub ul_color: i32,
}

impl Cell {
    pub const fn empty() -> Self {
        Self {
            char_code: 0x20,
            fg: DEFAULT_COLOR,
            bg: DEFAULT_COLOR,
            attrs: 0,
            ul_color: DEFAULT_COLOR,
        }
    }

    pub fn new(char_code: u32, fg: i32, bg: i32, attrs: u8, ul_color: i32) -> Self {
        Self {
            char_code,
            fg,
            bg,
            attrs,
            ul_color,
        }
    }

    pub fn equals(&self, other: &Self) -> bool {
        self.char_code == other.char_code
            && self.fg == other.fg
            && self.bg == other.bg
            && self.attrs == other.attrs
            && self.ul_color == other.ul_color
    }
}

/// High-level style descriptor (converted to Cell attributes).
#[derive(Debug, Clone, Default)]
pub struct Style {
    pub color: Option<String>,
    pub bg_color: Option<String>,
    pub bold: bool,
    pub dim: bool,
    pub italic: bool,
    pub underline: bool,
    pub strikethrough: bool,
    pub inverse: bool,
    pub hidden: bool,
}

impl Style {
    pub fn to_attrs(&self) -> u8 {
        let mut attrs: u8 = 0;
        if self.bold {
            attrs |= Attr::BOLD;
        }
        if self.dim {
            attrs |= Attr::DIM;
        }
        if self.italic {
            attrs |= Attr::ITALIC;
        }
        if self.underline {
            attrs |= Attr::UNDERLINE;
        }
        if self.strikethrough {
            attrs |= Attr::STRIKETHROUGH;
        }
        if self.inverse {
            attrs |= Attr::INVERSE;
        }
        if self.hidden {
            attrs |= Attr::HIDDEN;
        }
        attrs
    }

    pub fn to_fg(&self) -> i32 {
        self.color
            .as_ref()
            .map(|s| parse_color(Some(s.clone())))
            .unwrap_or(DEFAULT_COLOR)
    }

    pub fn to_bg(&self) -> i32 {
        self.bg_color
            .as_ref()
            .map(|s| parse_color(Some(s.clone())))
            .unwrap_or(DEFAULT_COLOR)
    }
}

/// Rectangle region.
#[derive(Debug, Clone, Copy, Default)]
pub struct Rect {
    pub x: i32,
    pub y: i32,
    pub width: u32,
    pub height: u32,
}

/// Border style name.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum BorderStyle {
    None,
    Single,
    Double,
    Heavy,
    Round,
    Ascii,
    Storm,
}

/// Box-drawing characters for borders.
#[derive(Debug, Clone)]
pub struct BorderChars {
    pub top_left: &'static str,
    pub top_right: &'static str,
    pub bottom_left: &'static str,
    pub bottom_right: &'static str,
    pub horizontal: &'static str,
    pub vertical: &'static str,
}

impl BorderChars {
    pub const SINGLE: Self = Self {
        top_left: "┌",
        top_right: "┐",
        bottom_left: "└",
        bottom_right: "┘",
        horizontal: "─",
        vertical: "│",
    };
    pub const DOUBLE: Self = Self {
        top_left: "╔",
        top_right: "╗",
        bottom_left: "╚",
        bottom_right: "╝",
        horizontal: "═",
        vertical: "║",
    };
    pub const HEAVY: Self = Self {
        top_left: "┏",
        top_right: "┓",
        bottom_left: "┗",
        bottom_right: "┛",
        horizontal: "━",
        vertical: "┃",
    };
    pub const ROUND: Self = Self {
        top_left: "╭",
        top_right: "╮",
        bottom_left: "╰",
        bottom_right: "╯",
        horizontal: "─",
        vertical: "│",
    };
    pub const ASCII: Self = Self {
        top_left: "+",
        top_right: "+",
        bottom_left: "+",
        bottom_right: "+",
        horizontal: "-",
        vertical: "|",
    };
    pub const STORM: Self = Self {
        top_left: "╺",
        top_right: "╸",
        bottom_left: "╺",
        bottom_right: "╸",
        horizontal: "━",
        vertical: "│",
    };

    pub fn from_style(style: BorderStyle) -> Self {
        match style {
            BorderStyle::None => Self::SINGLE,
            BorderStyle::Single => Self::SINGLE,
            BorderStyle::Double => Self::DOUBLE,
            BorderStyle::Heavy => Self::HEAVY,
            BorderStyle::Round => Self::ROUND,
            BorderStyle::Ascii => Self::ASCII,
            BorderStyle::Storm => Self::STORM,
        }
    }
}

pub const WIDE_CHAR_PLACEHOLDER: char = '\0';
pub const SPACE: u32 = 0x20;
