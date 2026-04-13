//! Unicode character width detection.

/// Returns the display width of a character in terminal cells.
pub fn char_width(ch: char) -> usize {
    let code = ch as u32;
    if code >= 0x20 && code <= 0x7e {
        return 1;
    }
    if code < 0x20 {
        return 0;
    }
    if code == 0x7f {
        return 0;
    }

    // Combining marks: width 0
    if (0x0300..=0x036f).contains(&code)
        || (0x1ab0..=0x1aff).contains(&code)
        || (0x1dc0..=0x1dff).contains(&code)
        || (0x20d0..=0x20ff).contains(&code)
        || (0xfe00..=0xfe0f).contains(&code)
        || (0xfe20..=0xfe2f).contains(&code)
        || code == 0x200b
        || code == 0x200c
        || code == 0x200d
        || code == 0xfeff
    {
        return 0;
    }

    // CJK and fullwidth: width 2
    if (0x1100..=0x115f).contains(&code)
        || (0x2e80..=0x303e).contains(&code)
        || (0x3040..=0x33bf).contains(&code)
        || (0x3400..=0x4dbf).contains(&code)
        || (0x4e00..=0xa4cf).contains(&code)
        || (0xa960..=0xa97f).contains(&code)
        || (0xac00..=0xd7af).contains(&code)
        || (0xf900..=0xfaff).contains(&code)
        || (0xfe10..=0xfe19).contains(&code)
        || (0xfe30..=0xfe6f).contains(&code)
        || (0xff01..=0xff60).contains(&code)
        || (0xffe0..=0xffe6).contains(&code)
    {
        return 2;
    }

    // Supplementary planes
    if (0x1f3fb..=0x1f3ff).contains(&code) {
        return 0;
    }
    if (0x1f300..=0x1f9ff).contains(&code)
        || (0x20000..=0x2fffd).contains(&code)
        || (0x30000..=0x3fffd).contains(&code)
    {
        return 2;
    }

    1
}

pub fn is_ascii(s: &str) -> bool {
    s.bytes().all(|b| b < 128)
}

pub fn string_width(s: &str) -> usize {
    s.chars().map(|ch| char_width(ch)).sum()
}
