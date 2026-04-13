//! RevealTransition component.

use crate::core::easing::Easing;

/// Reveal strategy.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RevealMode {
    Chars,
    Words,
    Lines,
}

/// Strategy for masking unrevealed content.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RevealMaskMode {
    Chars,
    Words,
    Lines,
}

/// Reveal transition that shows content by progress [0..1].
pub struct RevealTransition {
    pub content: String,
    pub progress: f32,
    pub mode: RevealMode,
    pub from_end: bool,
    pub duration_ms: u64,
    pub elapsed_ms: u64,
    pub easing: Easing,
    pub mask_char: Option<char>,
    pub mask_mode: RevealMaskMode,
    pub mask_word: String,
    pub mask_line: String,
    pub repeat_count: Option<u32>,
    pub cycle_index: u32,
    pub yoyo: bool,
    pub speed: f32,
}

impl RevealTransition {
    pub fn new(content: &str) -> Self {
        Self {
            content: content.to_string(),
            progress: 1.0,
            mode: RevealMode::Chars,
            from_end: false,
            duration_ms: 300,
            elapsed_ms: 300,
            easing: Easing::Linear,
            mask_char: None,
            mask_mode: RevealMaskMode::Chars,
            mask_word: "•••".to_string(),
            mask_line: "…".to_string(),
            repeat_count: Some(0),
            cycle_index: 0,
            yoyo: false,
            speed: 1.0,
        }
    }

    pub fn progress(mut self, progress: f32) -> Self {
        self.progress = progress.clamp(0.0, 1.0);
        self.elapsed_ms = (self.progress as f64 * self.duration_ms as f64).round() as u64;
        self
    }

    pub fn mode(mut self, mode: RevealMode) -> Self {
        self.mode = mode;
        self
    }

    pub fn from_end(mut self, from_end: bool) -> Self {
        self.from_end = from_end;
        self
    }

    pub fn duration(mut self, duration_ms: u64) -> Self {
        self.duration_ms = duration_ms.max(1);
        self
    }

    pub fn easing(mut self, easing: Easing) -> Self {
        self.easing = easing;
        self
    }

    pub fn tick(mut self, delta_ms: u64) -> Self {
        let scaled = ((delta_ms as f32) * self.speed).round().max(0.0) as u64;
        let mut remaining = scaled;
        while remaining > 0 {
            let left_in_cycle = self.duration_ms.saturating_sub(self.elapsed_ms);
            if remaining < left_in_cycle {
                self.elapsed_ms += remaining;
                break;
            }

            self.elapsed_ms = self.duration_ms;
            remaining -= left_in_cycle;

            if self.can_advance_cycle() {
                self.cycle_index = self.cycle_index.saturating_add(1);
                self.elapsed_ms = 0;
            } else {
                break;
            }
        }

        let linear = self.elapsed_ms as f64 / self.duration_ms as f64;
        let mut eased = (self.easing.to_fn())(linear).clamp(0.0, 1.0) as f32;
        if self.yoyo && self.cycle_index % 2 == 1 {
            eased = 1.0 - eased;
        }
        self.progress = eased;
        self
    }

    pub fn tick_by(mut self, delta: f32) -> Self {
        let scaled = ((self.duration_ms as f32) * delta.max(0.0)).round() as u64;
        self = self.tick(scaled);
        self
    }

    pub fn speed(mut self, speed: f32) -> Self {
        self.speed = speed.max(0.01);
        self
    }

    pub fn repeat(mut self, repeat_count: u32) -> Self {
        self.repeat_count = Some(repeat_count);
        self
    }

    pub fn repeat_infinite(mut self, enabled: bool) -> Self {
        self.repeat_count = if enabled { None } else { Some(0) };
        self
    }

    pub fn yoyo(mut self, yoyo: bool) -> Self {
        self.yoyo = yoyo;
        self
    }

    fn can_advance_cycle(&self) -> bool {
        match self.repeat_count {
            Some(r) => self.cycle_index < r,
            None => true,
        }
    }

    pub fn mask_char(mut self, mask_char: Option<char>) -> Self {
        self.mask_char = mask_char;
        self
    }

    pub fn mask_mode(mut self, mask_mode: RevealMaskMode) -> Self {
        self.mask_mode = mask_mode;
        self
    }

    pub fn mask_word(mut self, mask_word: &str) -> Self {
        self.mask_word = mask_word.to_string();
        self
    }

    pub fn mask_line(mut self, mask_line: &str) -> Self {
        self.mask_line = mask_line.to_string();
        self
    }

    pub fn render(&self) -> String {
        let revealed = match self.mode {
            RevealMode::Chars => reveal_chars(&self.content, self.progress, self.from_end),
            RevealMode::Words => reveal_words(&self.content, self.progress, self.from_end),
            RevealMode::Lines => reveal_lines(&self.content, self.progress, self.from_end),
        };

        match self.mask_mode {
            RevealMaskMode::Chars => {
                if let Some(mask) = self.mask_char {
                    mask_chars(&self.content, revealed.chars().count(), self.from_end, mask)
                } else {
                    revealed
                }
            }
            RevealMaskMode::Words => {
                let total = self.content.split_whitespace().count();
                let visible = revealed.split_whitespace().count().min(total);
                mask_words(&self.content, visible, self.from_end, &self.mask_word)
            }
            RevealMaskMode::Lines => {
                let total = self.content.lines().count();
                let visible = revealed.lines().count().min(total);
                mask_lines(&self.content, visible, self.from_end, &self.mask_line)
            }
        }
    }
}

fn mask_words(content: &str, visible: usize, from_end: bool, mask: &str) -> String {
    let words: Vec<&str> = content.split_whitespace().collect();
    let total = words.len();
    if total == 0 {
        return String::new();
    }

    if from_end {
        words
            .iter()
            .enumerate()
            .map(|(i, w)| {
                if i + visible >= total {
                    (*w).to_string()
                } else {
                    mask.to_string()
                }
            })
            .collect::<Vec<_>>()
            .join(" ")
    } else {
        words
            .iter()
            .enumerate()
            .map(|(i, w)| {
                if i < visible {
                    (*w).to_string()
                } else {
                    mask.to_string()
                }
            })
            .collect::<Vec<_>>()
            .join(" ")
    }
}

fn mask_lines(content: &str, visible: usize, from_end: bool, mask: &str) -> String {
    let lines: Vec<&str> = content.lines().collect();
    let total = lines.len();
    if total == 0 {
        return String::new();
    }

    if from_end {
        lines
            .iter()
            .enumerate()
            .map(|(i, l)| {
                if i + visible >= total {
                    (*l).to_string()
                } else {
                    mask.to_string()
                }
            })
            .collect::<Vec<_>>()
            .join("\n")
    } else {
        lines
            .iter()
            .enumerate()
            .map(|(i, l)| {
                if i < visible {
                    (*l).to_string()
                } else {
                    mask.to_string()
                }
            })
            .collect::<Vec<_>>()
            .join("\n")
    }
}

fn mask_chars(content: &str, visible: usize, from_end: bool, mask: char) -> String {
    let chars: Vec<char> = content.chars().collect();
    let n = chars.len();
    if from_end {
        chars
            .iter()
            .enumerate()
            .map(|(i, ch)| if i + visible >= n { *ch } else { mask })
            .collect()
    } else {
        chars
            .iter()
            .enumerate()
            .map(|(i, ch)| if i < visible { *ch } else { mask })
            .collect()
    }
}

fn reveal_chars(content: &str, progress: f32, from_end: bool) -> String {
    let total = content.chars().count();
    let visible = ((total as f32) * progress.clamp(0.0, 1.0)).round() as usize;
    if from_end {
        content
            .chars()
            .rev()
            .take(visible.min(total))
            .collect::<String>()
            .chars()
            .rev()
            .collect()
    } else {
        content.chars().take(visible.min(total)).collect()
    }
}

fn reveal_words(content: &str, progress: f32, from_end: bool) -> String {
    let words: Vec<&str> = content.split_whitespace().collect();
    let total = words.len();
    let visible = ((total as f32) * progress.clamp(0.0, 1.0)).round() as usize;
    if from_end {
        words[total.saturating_sub(visible)..].join(" ")
    } else {
        words[..visible.min(total)].join(" ")
    }
}

fn reveal_lines(content: &str, progress: f32, from_end: bool) -> String {
    let lines: Vec<&str> = content.lines().collect();
    let total = lines.len();
    let visible = ((total as f32) * progress.clamp(0.0, 1.0)).round() as usize;
    if from_end {
        lines[total.saturating_sub(visible)..].join("\n")
    } else {
        lines[..visible.min(total)].join("\n")
    }
}

impl crate::reconciler::paint::Paint for RevealTransition {
    fn paint(
        &self,
        buffer: &mut crate::core::buffer::ScreenBuffer,
        x: usize,
        y: usize,
        width: usize,
        clip: &crate::reconciler::renderer::ClipRect,
    ) {
        let rendered = self.render();
        let plain = strip_ansi(&rendered);
        crate::reconciler::renderer::paint_text_with_bg(
            buffer,
            x,
            y,
            width,
            &plain,
            crate::core::types::DEFAULT_COLOR,
            crate::core::types::DEFAULT_COLOR,
            crate::core::types::Attr::NONE,
            crate::core::types::DEFAULT_COLOR,
            clip,
        );
    }

    fn natural_height(&self, _width: usize) -> usize {
        let rendered = self.render();
        let plain = strip_ansi(&rendered);
        plain.lines().count().max(1)
    }
}

fn strip_ansi(s: &str) -> String {
    let mut result = String::with_capacity(s.len());
    let bytes = s.as_bytes();
    let mut i = 0;
    while i < bytes.len() {
        if bytes[i] == 0x1b && i + 1 < bytes.len() && bytes[i + 1] == b'[' {
            i += 2;
            while i < bytes.len() && !bytes[i].is_ascii_alphabetic() {
                i += 1;
            }
            if i < bytes.len() {
                i += 1;
            }
        } else {
            result.push(bytes[i] as char);
            i += 1;
        }
    }
    result
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_reveal_chars() {
        let r = RevealTransition::new("hello").progress(0.4);
        assert_eq!(r.render(), "he");
    }

    #[test]
    fn test_reveal_words_from_end() {
        let r = RevealTransition::new("a b c d")
            .mode(RevealMode::Words)
            .progress(0.5)
            .from_end(true);
        assert_eq!(r.render(), "c d");
    }

    #[test]
    fn test_reveal_tick() {
        let r = RevealTransition::new("abcd")
            .progress(0.0)
            .duration(100)
            .tick(50);
        assert!(r.progress > 0.0);
    }

    #[test]
    fn test_reveal_speed_scales_tick() {
        let slow = RevealTransition::new("abcd")
            .progress(0.0)
            .duration(100)
            .speed(0.5)
            .tick(50);
        let fast = RevealTransition::new("abcd")
            .progress(0.0)
            .duration(100)
            .speed(2.0)
            .tick(50);
        assert!(fast.progress > slow.progress);
    }

    #[test]
    fn test_reveal_tick_by_scales_duration() {
        let r = RevealTransition::new("abcd")
            .progress(0.0)
            .duration(200)
            .tick_by(0.5);
        assert!(r.progress > 0.45 && r.progress < 0.55);
    }

    #[test]
    fn test_reveal_mask_chars() {
        let r = RevealTransition::new("hello")
            .progress(0.4)
            .mask_char(Some('•'));
        assert_eq!(r.render(), "he•••");
    }

    #[test]
    fn test_reveal_mask_words() {
        let r = RevealTransition::new("alpha beta gamma")
            .mode(RevealMode::Words)
            .progress(0.34)
            .mask_mode(RevealMaskMode::Words)
            .mask_word("***");
        assert_eq!(r.render(), "alpha *** ***");
    }

    #[test]
    fn test_reveal_mask_lines_from_end() {
        let r = RevealTransition::new("l1\nl2\nl3")
            .mode(RevealMode::Lines)
            .progress(0.67)
            .from_end(true)
            .mask_mode(RevealMaskMode::Lines)
            .mask_line("...");
        assert_eq!(r.render(), "...\nl2\nl3");
    }

    #[test]
    fn test_reveal_yoyo_repeat_progress() {
        let r = RevealTransition::new("abcd")
            .progress(0.0)
            .duration(100)
            .repeat(2)
            .yoyo(true)
            .tick(100)
            .tick(25);
        assert_eq!(r.cycle_index, 1);
        assert!(r.progress < 1.0);
    }

    #[test]
    fn test_reveal_repeat_limit_stops() {
        let r = RevealTransition::new("abcd")
            .progress(0.0)
            .duration(100)
            .repeat(1)
            .tick(250);
        assert_eq!(r.cycle_index, 1);
        assert_eq!(r.elapsed_ms, 100);
        assert!((r.progress - 1.0).abs() < f32::EPSILON);
    }
}
