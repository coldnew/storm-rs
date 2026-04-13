//! Time-travel debugging — record and replay frame history.

use crate::core::buffer::ScreenBuffer;
use crate::core::types::{Attr, Cell, DEFAULT_COLOR};
use std::time::Instant;

#[derive(Debug, Clone, PartialEq)]
pub enum FrameTrigger {
    Commit,
    Repaint,
    Resize,
    Animation,
}

#[derive(Debug, Clone)]
pub struct FrameSnapshot {
    pub frame: u64,
    pub timestamp: f64,
    pub chars: Vec<char>,
    pub fgs: Vec<i32>,
    pub bgs: Vec<i32>,
    pub attrs: Vec<u8>,
    pub ul_colors: Vec<i32>,
    pub width: usize,
    pub height: usize,
    pub trigger: FrameTrigger,
    pub paint_ms: f64,
    pub cells_changed: usize,
}

#[derive(Debug, Clone)]
pub struct TimeTravelState {
    pub is_active: bool,
    pub current_index: usize,
    pub frame_count: usize,
    pub current_snapshot: Option<FrameSnapshot>,
}

struct CircularBuffer<T> {
    buffer: Vec<Option<T>>,
    head: usize,
    count: usize,
    capacity: usize,
}

impl<T> CircularBuffer<T> {
    fn new(capacity: usize) -> Self {
        Self {
            buffer: (0..capacity).map(|_| None).collect(),
            head: 0,
            count: 0,
            capacity,
        }
    }

    fn push(&mut self, item: T) {
        self.buffer[self.head] = Some(item);
        self.head = (self.head + 1) % self.capacity;
        if self.count < self.capacity {
            self.count += 1;
        }
    }

    fn get(&self, index: usize) -> Option<&T> {
        if index >= self.count {
            return None;
        }
        let real_index = (self.head + self.capacity - self.count + index) % self.capacity;
        self.buffer[real_index].as_ref()
    }

    fn len(&self) -> usize {
        self.count
    }

    fn newest(&self) -> Option<&T> {
        if self.count == 0 {
            return None;
        }
        self.buffer[(self.head + self.capacity - 1) % self.capacity].as_ref()
    }
}

fn count_changed_cells(
    prev: &FrameSnapshot,
    cur_chars: &[char],
    cur_fgs: &[i32],
    cur_bgs: &[i32],
    cur_attrs: &[u8],
    cur_ul_colors: &[i32],
    size: usize,
) -> usize {
    let mut changed = 0;
    for i in 0..size {
        if i >= prev.chars.len()
            || cur_chars[i] != prev.chars[i]
            || cur_fgs[i] != prev.fgs[i]
            || cur_bgs[i] != prev.bgs[i]
            || cur_attrs[i] != prev.attrs[i]
            || cur_ul_colors[i] != prev.ul_colors[i]
        {
            changed += 1;
        }
    }
    changed
}

pub struct TimeTravel {
    frames: CircularBuffer<FrameSnapshot>,
    frame_counter: u64,
    active: bool,
    current_index: usize,
    start_time: Instant,
    max_frames: usize,
}

impl TimeTravel {
    pub fn new(max_frames: usize) -> Self {
        Self {
            frames: CircularBuffer::new(max_frames),
            frame_counter: 0,
            active: false,
            current_index: 0,
            start_time: Instant::now(),
            max_frames,
        }
    }

    pub fn capture_frame(&mut self, buffer: &ScreenBuffer, trigger: FrameTrigger, paint_ms: f64) {
        if self.active {
            return;
        }

        let size = buffer.width * buffer.height;
        let mut chars = Vec::with_capacity(size);
        let mut fgs = Vec::with_capacity(size);
        let mut bgs = Vec::with_capacity(size);
        let mut attrs = Vec::with_capacity(size);
        let mut ul_colors = Vec::with_capacity(size);

        for y in 0..buffer.height {
            for x in 0..buffer.width {
                chars.push(buffer.get_char(x, y));
                fgs.push(buffer.get_fg(x, y));
                bgs.push(buffer.get_bg(x, y));
                attrs.push(buffer.get_attrs(x, y));
                ul_colors.push(buffer.get_ul_color(x, y));
            }
        }

        let cells_changed = match self.frames.newest() {
            Some(prev) if prev.width == buffer.width && prev.height == buffer.height => {
                count_changed_cells(prev, &chars, &fgs, &bgs, &attrs, &ul_colors, size)
            }
            _ => size,
        };

        let snapshot = FrameSnapshot {
            frame: self.frame_counter,
            timestamp: self.start_time.elapsed().as_secs_f64() * 1000.0,
            chars,
            fgs,
            bgs,
            attrs,
            ul_colors,
            width: buffer.width,
            height: buffer.height,
            trigger,
            paint_ms,
            cells_changed,
        };

        self.frame_counter += 1;
        self.frames.push(snapshot);
    }

    pub fn enter(&mut self) {
        if self.frames.len() == 0 {
            return;
        }
        self.active = true;
        self.current_index = self.frames.len() - 1;
    }

    pub fn exit(&mut self) {
        self.active = false;
    }

    pub fn toggle(&mut self) {
        if self.active {
            self.exit();
        } else {
            self.enter();
        }
    }

    pub fn prev_frame(&mut self) {
        if !self.active || self.frames.len() == 0 {
            return;
        }
        self.current_index = self.current_index.saturating_sub(1);
    }

    pub fn next_frame(&mut self) {
        if !self.active || self.frames.len() == 0 {
            return;
        }
        self.current_index = (self.current_index + 1).min(self.frames.len() - 1);
    }

    pub fn go_to_frame(&mut self, index: usize) {
        if !self.active || self.frames.len() == 0 {
            return;
        }
        self.current_index = index.min(self.frames.len() - 1);
    }

    pub fn get_state(&self) -> TimeTravelState {
        let snapshot = if self.active {
            self.frames.get(self.current_index).cloned()
        } else {
            None
        };
        TimeTravelState {
            is_active: self.active,
            current_index: self.current_index,
            frame_count: self.frames.len(),
            current_snapshot: snapshot,
        }
    }

    pub fn get_snapshot(&self, index: usize) -> Option<&FrameSnapshot> {
        self.frames.get(index)
    }

    pub fn is_active(&self) -> bool {
        self.active
    }

    pub fn frame_count(&self) -> usize {
        self.frames.len()
    }

    pub fn restore_snapshot(&self, buffer: &mut ScreenBuffer, snapshot: &FrameSnapshot) {
        let copy_w = snapshot.width.min(buffer.width);
        let copy_h = snapshot.height.min(buffer.height);

        for y in 0..copy_h {
            let src_base = y * snapshot.width;
            for x in 0..copy_w {
                let si = src_base + x;
                if si >= snapshot.chars.len() {
                    break;
                }
                let fg = if si < snapshot.fgs.len() {
                    snapshot.fgs[si]
                } else {
                    DEFAULT_COLOR
                };
                let bg = if si < snapshot.bgs.len() {
                    snapshot.bgs[si]
                } else {
                    DEFAULT_COLOR
                };
                let attr = if si < snapshot.attrs.len() {
                    snapshot.attrs[si]
                } else {
                    0
                };
                let ul = if si < snapshot.ul_colors.len() {
                    snapshot.ul_colors[si]
                } else {
                    DEFAULT_COLOR
                };
                let cell = Cell::new(snapshot.chars[si] as u32, fg, bg, attr, ul);
                buffer.set_cell(x, y, &cell);
            }
        }
    }

    pub fn draw_status_bar(&self, buffer: &mut ScreenBuffer) {
        let snapshot = match self.frames.get(self.current_index) {
            Some(s) => s,
            None => return,
        };

        let status_y = if buffer.height == 0 {
            return;
        } else {
            buffer.height - 1
        };

        let trigger_str = match snapshot.trigger {
            FrameTrigger::Commit => "commit",
            FrameTrigger::Repaint => "repaint",
            FrameTrigger::Resize => "resize",
            FrameTrigger::Animation => "animation",
        };

        let label = format!(
            "[Time Travel] Frame {}/{} | trigger: {} | {} cells changed | paint: {:.1}ms | \u{2190}\u{2192} navigate | Esc exit",
            self.current_index + 1,
            self.frames.len(),
            trigger_str,
            snapshot.cells_changed,
            snapshot.paint_ms,
        );

        let col_surf_overlay = crate::core::types::rgb(0x1C, 0x1C, 0x2E);
        let col_warning = crate::core::types::rgb(0xFF, 0xCB, 0x6B);
        let col_text_dim = crate::core::types::rgb(0x80, 0x80, 0x80);

        buffer.fill(
            0,
            status_y as isize,
            buffer.width,
            1,
            ' ',
            col_text_dim,
            col_surf_overlay,
            Attr::NONE,
            DEFAULT_COLOR,
        );

        let prefix = "[Time Travel]";
        buffer.write_string(
            0,
            status_y as isize,
            prefix,
            col_warning,
            col_surf_overlay,
            Attr::BOLD,
            buffer.width,
            DEFAULT_COLOR,
        );

        let rest = &label[prefix.len()..];
        buffer.write_string(
            prefix.len() as isize,
            status_y as isize,
            rest,
            col_text_dim,
            col_surf_overlay,
            Attr::NONE,
            buffer.width,
            DEFAULT_COLOR,
        );

        if buffer.height >= 3 {
            let bar_y = buffer.height - 2;
            let col_brand_lt = crate::core::types::rgb(0xB4, 0xD5, 0xFF);
            let col_text_dim2 = crate::core::types::rgb(0x80, 0x80, 0x80);

            buffer.fill(
                0,
                bar_y as isize,
                buffer.width,
                1,
                ' ',
                col_text_dim2,
                col_surf_overlay,
                Attr::NONE,
                DEFAULT_COLOR,
            );

            let bar_width = (buffer.width.saturating_sub(4)).min(self.frames.len());
            if bar_width > 0 && self.frames.len() > 1 {
                let thumb_pos = ((self.current_index as f64 / (self.frames.len() - 1) as f64)
                    * (bar_width - 1) as f64)
                    .round() as usize;
                for i in 0..bar_width {
                    let x = 2 + i;
                    if x >= buffer.width {
                        break;
                    }
                    let is_thumb = i == thumb_pos;
                    let cell = Cell::new(
                        if is_thumb { '\u{2588}' } else { '\u{2591}' } as u32,
                        if is_thumb {
                            col_brand_lt
                        } else {
                            col_text_dim2
                        },
                        col_surf_overlay,
                        Attr::NONE,
                        DEFAULT_COLOR,
                    );
                    buffer.set_cell(x, bar_y, &cell);
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_time_travel_creation() {
        let tt = TimeTravel::new(120);
        assert!(!tt.is_active());
        assert_eq!(tt.frame_count(), 0);
    }

    #[test]
    fn test_time_travel_enter_exit() {
        let mut tt = TimeTravel::new(120);
        let buf = ScreenBuffer::new(80, 24);
        tt.capture_frame(&buf, FrameTrigger::Repaint, 0.0);
        tt.enter();
        assert!(tt.is_active());
        tt.exit();
        assert!(!tt.is_active());
    }

    #[test]
    fn test_time_travel_toggle() {
        let mut tt = TimeTravel::new(120);
        let buf = ScreenBuffer::new(80, 24);
        tt.capture_frame(&buf, FrameTrigger::Repaint, 0.0);
        tt.toggle();
        assert!(tt.is_active());
        tt.toggle();
        assert!(!tt.is_active());
    }

    #[test]
    fn test_time_travel_no_frames() {
        let mut tt = TimeTravel::new(120);
        tt.enter();
        assert!(!tt.is_active());
    }

    #[test]
    fn test_time_travel_capture_while_active() {
        let mut tt = TimeTravel::new(120);
        let buf = ScreenBuffer::new(80, 24);
        tt.capture_frame(&buf, FrameTrigger::Repaint, 0.0);
        tt.enter();
        let count_before = tt.frame_count();
        tt.capture_frame(&buf, FrameTrigger::Repaint, 0.0);
        assert_eq!(tt.frame_count(), count_before);
    }

    #[test]
    fn test_time_travel_navigation() {
        let mut tt = TimeTravel::new(120);
        let buf = ScreenBuffer::new(80, 24);
        for _ in 0..5 {
            tt.capture_frame(&buf, FrameTrigger::Repaint, 0.0);
        }
        tt.enter();
        assert_eq!(tt.get_state().current_index, 4);
        tt.prev_frame();
        assert_eq!(tt.get_state().current_index, 3);
        tt.next_frame();
        assert_eq!(tt.get_state().current_index, 4);
    }

    #[test]
    fn test_time_travel_get_snapshot() {
        let mut tt = TimeTravel::new(120);
        let buf = ScreenBuffer::new(80, 24);
        tt.capture_frame(&buf, FrameTrigger::Commit, 5.0);
        let snap = tt.get_snapshot(0).unwrap();
        assert_eq!(snap.width, 80);
        assert_eq!(snap.height, 24);
        assert!(matches!(snap.trigger, FrameTrigger::Commit));
    }

    #[test]
    fn test_circular_buffer() {
        let mut buf: CircularBuffer<i32> = CircularBuffer::new(3);
        buf.push(1);
        buf.push(2);
        buf.push(3);
        assert_eq!(buf.len(), 3);
        assert_eq!(*buf.get(0).unwrap(), 1);
        assert_eq!(*buf.get(2).unwrap(), 3);
        buf.push(4);
        assert_eq!(buf.len(), 3);
        assert_eq!(*buf.get(0).unwrap(), 2);
        assert_eq!(*buf.get(2).unwrap(), 4);
    }

    #[test]
    fn test_circular_buffer_newest() {
        let mut buf: CircularBuffer<i32> = CircularBuffer::new(3);
        assert!(buf.newest().is_none());
        buf.push(10);
        buf.push(20);
        assert_eq!(*buf.newest().unwrap(), 20);
    }
}
