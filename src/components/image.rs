//! Image component.

/// Image protocol choice.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ImageProtocol {
    Auto,
    Kitty,
    Sixel,
    Ascii,
}

/// Image fit mode.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ImageFit {
    Contain,
    Cover,
    Stretch,
}

/// Image component metadata and fallback rendering.
pub struct Image {
    pub source: String,
    pub width: usize,
    pub height: usize,
    pub protocol: ImageProtocol,
    pub alt: String,
    pub fit: ImageFit,
    pub frame_index: usize,
    pub frame_count: usize,
    pub frame_speed: f32,
    pub frame_accum: f32,
    pub repeat_count: Option<u32>,
    pub cycle_index: u32,
    pub yoyo: bool,
    pub reverse: bool,
}

impl Image {
    pub fn new(source: &str) -> Self {
        Self {
            source: source.to_string(),
            width: 24,
            height: 8,
            protocol: ImageProtocol::Auto,
            alt: "image".to_string(),
            fit: ImageFit::Contain,
            frame_index: 0,
            frame_count: 1,
            frame_speed: 1.0,
            frame_accum: 0.0,
            repeat_count: None,
            cycle_index: 0,
            yoyo: false,
            reverse: false,
        }
    }

    pub fn size(mut self, width: usize, height: usize) -> Self {
        self.width = width.max(1);
        self.height = height.max(1);
        self
    }

    pub fn protocol(mut self, protocol: ImageProtocol) -> Self {
        self.protocol = protocol;
        self
    }

    pub fn alt(mut self, alt: &str) -> Self {
        self.alt = alt.to_string();
        self
    }

    pub fn fit(mut self, fit: ImageFit) -> Self {
        self.fit = fit;
        self
    }

    pub fn frames(mut self, frame_count: usize) -> Self {
        self.frame_count = frame_count.max(1);
        self.frame_index = self.frame_index.min(self.frame_count - 1);
        self.reverse = false;
        self
    }

    pub fn frame(mut self, frame_index: usize) -> Self {
        self.frame_index = if self.frame_count == 0 {
            0
        } else {
            frame_index % self.frame_count.max(1)
        };
        self
    }

    pub fn tick(mut self) -> Self {
        self = self.tick_by(1.0);
        self
    }

    pub fn speed(mut self, speed: f32) -> Self {
        self.frame_speed = speed.max(0.01);
        self
    }

    pub fn repeat(mut self, count: u32) -> Self {
        self.repeat_count = Some(count);
        self
    }

    pub fn repeat_infinite(mut self) -> Self {
        self.repeat_count = None;
        self
    }

    pub fn yoyo(mut self, enabled: bool) -> Self {
        self.yoyo = enabled;
        self
    }

    pub fn tick_by(mut self, delta: f32) -> Self {
        if self.frame_count <= 1 {
            return self;
        }

        self.frame_accum += delta.max(0.0) * self.frame_speed;
        while self.frame_accum >= 1.0 {
            self.frame_accum -= 1.0;
            self.advance_frame();
        }
        self
    }

    fn advance_frame(&mut self) {
        if !self.reverse {
            if self.frame_index + 1 < self.frame_count {
                self.frame_index += 1;
            } else if self.can_advance_cycle() {
                self.cycle_index = self.cycle_index.saturating_add(1);
                if self.yoyo {
                    self.reverse = true;
                    self.frame_index = self.frame_count.saturating_sub(2);
                } else {
                    self.frame_index = 0;
                }
            } else {
                self.frame_index = self.frame_count - 1;
            }
        } else if self.frame_index > 0 {
            self.frame_index -= 1;
        } else if self.can_advance_cycle() {
            self.cycle_index = self.cycle_index.saturating_add(1);
            if self.yoyo {
                self.reverse = false;
                self.frame_index = (1).min(self.frame_count - 1);
            } else {
                self.frame_index = self.frame_count - 1;
            }
        } else {
            self.frame_index = 0;
        }
    }

    fn can_advance_cycle(&self) -> bool {
        match self.repeat_count {
            None => true,
            Some(max) => self.cycle_index < max,
        }
    }

    pub fn effective_protocol(&self) -> ImageProtocol {
        if self.protocol != ImageProtocol::Auto {
            return self.protocol;
        }
        let lower = self.source.to_lowercase();
        if lower.ends_with(".sixel") {
            ImageProtocol::Sixel
        } else if lower.ends_with(".kitty") {
            ImageProtocol::Kitty
        } else {
            ImageProtocol::Ascii
        }
    }

    pub fn render(&self) -> String {
        let p = match self.effective_protocol() {
            ImageProtocol::Auto => "auto",
            ImageProtocol::Kitty => "kitty",
            ImageProtocol::Sixel => "sixel",
            ImageProtocol::Ascii => "ascii",
        };
        let fit = match self.fit {
            ImageFit::Contain => "contain",
            ImageFit::Cover => "cover",
            ImageFit::Stretch => "stretch",
        };
        format!(
            "[Image {}x{} protocol={} fit={} frame={}/{} src={} alt=\"{}\"]",
            self.width,
            self.height,
            p,
            fit,
            self.frame_index + 1,
            self.frame_count,
            self.source,
            self.alt
        )
    }
}

impl crate::reconciler::paint::Paint for Image {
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
    fn test_image_protocol_auto_detection() {
        let img = Image::new("photo.sixel");
        assert_eq!(img.effective_protocol(), ImageProtocol::Sixel);
    }

    #[test]
    fn test_image_frame_tick() {
        let img = Image::new("anim.gif").frames(3).frame(2).tick();
        assert_eq!(img.frame_index, 0);
    }

    #[test]
    fn test_image_repeat_limit_stops() {
        let img = Image::new("anim.gif")
            .frames(3)
            .speed(10.0)
            .repeat(0)
            .tick_by(10.0);
        assert_eq!(img.frame_index, 2);
    }

    #[test]
    fn test_image_yoyo_reverses() {
        let img = Image::new("anim.gif")
            .frames(3)
            .repeat_infinite()
            .yoyo(true)
            .speed(1.0)
            .tick_by(3.0);
        assert!(img.reverse);
    }
}
