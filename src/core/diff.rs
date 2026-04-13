use crate::core::ansi::{
    bg_color, cursor_to, diff_sgr, full_sgr, CSI, CURSOR_HIDE, CURSOR_SHOW, RESET, SYNC_END,
    SYNC_START,
};
use crate::core::buffer::ScreenBuffer;
use crate::core::render_context::RenderContext;
use crate::core::types::{Attr, DEFAULT_COLOR, WIDE_CHAR_PLACEHOLDER};

/// Result of a diff operation with ANSI output string.
#[derive(Debug)]
pub struct DiffResult {
    pub output: String,
    pub changed_lines: usize,
    pub total_lines: usize,
}

/// Link range for OSC 8 hyperlinks on a specific row.
#[derive(Debug, Clone)]
pub struct LinkRange {
    pub x1: usize,
    pub x2: usize,
    pub y: usize,
    pub url: String,
}

/// Scroll view frame state for scroll optimization.
#[derive(Debug, Clone)]
pub struct ScrollViewFrame {
    pub scroll_top: usize,
    pub screen_x1: usize,
    pub screen_x2: usize,
    pub screen_y1: usize,
    pub screen_y2: usize,
}

const RAINBOW_COLORS: [i32; 8] = [196, 208, 226, 46, 51, 21, 93, 201];

struct CellRun {
    start_x: usize,
    end_x: usize,
}

pub struct DiffRenderer {
    prev_lines: Vec<String>,
    prev_buffer: Option<ScreenBuffer>,
    buffer_a: Option<ScreenBuffer>,
    buffer_b: Option<ScreenBuffer>,
    cursor_visible: bool,
    debug_rainbow: bool,
    rainbow_index: usize,
}

impl DiffRenderer {
    pub fn new(_width: usize, _height: usize) -> Self {
        Self {
            prev_lines: Vec::new(),
            prev_buffer: None,
            buffer_a: None,
            buffer_b: None,
            cursor_visible: true,
            debug_rainbow: false,
            rainbow_index: 0,
        }
    }

    pub fn set_debug_rainbow(&mut self, enabled: bool) {
        self.debug_rainbow = enabled;
    }

    fn swap_prev_buffer(&mut self, next: &ScreenBuffer) {
        let w = next.width;
        let h = next.height;

        if self.buffer_a.is_none() {
            self.buffer_a = Some(next.clone());
            self.prev_buffer = self.buffer_a.as_ref().map(|b| b.clone());
        } else if self.buffer_b.is_none() {
            self.buffer_b = Some(next.clone());
            self.prev_buffer = self.buffer_b.as_ref().map(|b| b.clone());
        } else {
            let target_is_a = self.prev_buffer.as_ref().map_or(true, |pb| {
                self.buffer_a
                    .as_ref()
                    .map_or(true, |ba| pb.width == ba.width && pb.height == ba.height)
            });

            let target = if target_is_a {
                self.buffer_b.as_mut().unwrap()
            } else {
                self.buffer_a.as_mut().unwrap()
            };

            if target.width != w || target.height != h {
                let new_buf = ScreenBuffer::new(w, h);
                if target_is_a {
                    self.buffer_b = Some(new_buf);
                } else {
                    self.buffer_a = Some(new_buf);
                }
            }

            let target = if target_is_a {
                self.buffer_b.as_mut().unwrap()
            } else {
                self.buffer_a.as_mut().unwrap()
            };
            target.copy_painted_rows_from(next);
            self.prev_buffer = if target_is_a {
                self.buffer_b.as_ref().map(|b| b.clone())
            } else {
                self.buffer_a.as_ref().map(|b| b.clone())
            };
        }
    }

    pub fn render(
        &mut self,
        next: &ScreenBuffer,
        links: &[LinkRange],
        ctx: Option<&RenderContext>,
    ) -> DiffResult {
        if let Some(render_ctx) = ctx {
            if !render_ctx.layout_invalidated {
                if let Some(scroll_cmd) = self.try_scroll_region(render_ctx, next) {
                    self.swap_prev_buffer(next);
                    // Invalidate prev_lines for rows in the scroll region
                    // so the next diff re-renders them
                    for line in self.prev_lines.iter_mut() {
                        *line = String::new();
                    }
                    return DiffResult {
                        output: scroll_cmd,
                        changed_lines: 0,
                        total_lines: next.height,
                    };
                }
            }
        }

        let h = next.height;
        let w = next.width;

        let mut links_by_row: std::collections::HashMap<usize, Vec<&LinkRange>> =
            std::collections::HashMap::new();
        for link in links {
            links_by_row.entry(link.y).or_default().push(link);
        }

        let mut next_lines: Vec<String> = Vec::with_capacity(h);
        let mut changed_rows: Vec<bool> = Vec::with_capacity(h);

        for y in 0..h {
            if !next.was_row_painted(y) {
                changed_rows.push(false);
                next_lines.push(self.prev_lines.get(y).cloned().unwrap_or_default());
            } else if let Some(prev) = &self.prev_buffer {
                if next.row_equals(prev, y) {
                    changed_rows.push(false);
                    next_lines.push(self.prev_lines.get(y).cloned().unwrap_or_default());
                } else {
                    changed_rows.push(true);
                    next_lines.push(String::new());
                }
            } else {
                changed_rows.push(true);
                next_lines.push(String::new());
            }
        }

        for y in 0..h {
            if !changed_rows[y] {
                continue;
            }
            let _has_links = links_by_row.contains_key(&y);
            let row_links = links_by_row
                .get(&y)
                .map(|v| v.iter().map(|l| (*l).clone()).collect::<Vec<_>>());
            next_lines[y] = self.render_line(next, y, w, row_links.as_deref());
        }

        let mut actual_changed = 0;
        for y in 0..h {
            if next_lines[y] != self.prev_lines.get(y).cloned().unwrap_or_default() {
                actual_changed += 1;
            }
        }

        if actual_changed == 0 {
            self.prev_lines = next_lines;
            self.swap_prev_buffer(next);
            return DiffResult {
                output: String::new(),
                changed_lines: 0,
                total_lines: h,
            };
        }

        let many_changes = actual_changed > h / 2;
        let use_cell_diff = !many_changes && self.prev_buffer.is_some();

        let mut parts: Vec<String> = Vec::new();
        parts.push(SYNC_START.to_string());
        if self.cursor_visible {
            parts.push(CURSOR_HIDE.to_string());
        }

        let mut image_skip_rows = std::collections::HashSet::new();
        if let Some(ctx) = ctx {
            for (row, ranges) in &ctx.image_regions {
                for (x1, x2) in ranges {
                    if *x1 == 0 && *x2 >= w {
                        image_skip_rows.insert(*row);
                    }
                }
            }
        }

        if use_cell_diff {
            let prev = self.prev_buffer.as_ref().unwrap();
            for y in 0..h {
                if image_skip_rows.contains(&y) {
                    continue;
                }
                if next_lines[y] == self.prev_lines.get(y).cloned().unwrap_or_default() {
                    continue;
                }

                let debug_color = if self.debug_rainbow {
                    let c = RAINBOW_COLORS[self.rainbow_index % RAINBOW_COLORS.len()];
                    self.rainbow_index += 1;
                    Some(c)
                } else {
                    None
                };

                let row_links = links_by_row
                    .get(&y)
                    .map(|v| v.iter().map(|l| (*l).clone()).collect::<Vec<_>>());

                if prev.width == next.width && y < prev.height {
                    self.render_changed_cells(
                        next,
                        prev,
                        y,
                        w,
                        row_links.as_deref(),
                        &mut parts,
                        debug_color,
                    );
                } else {
                    parts.push(cursor_to(y, 0));
                    if let Some(dc) = debug_color {
                        parts.push(bg_color(dc));
                    }
                    parts.push(next_lines[y].clone());
                    if !self.line_full_width(next, y, w) {
                        parts.push(format!("{}K", CSI));
                    }
                }
            }
        } else {
            for y in 0..h {
                if image_skip_rows.contains(&y) {
                    continue;
                }
                if !many_changes
                    && next_lines[y] == self.prev_lines.get(y).cloned().unwrap_or_default()
                {
                    continue;
                }
                parts.push(cursor_to(y, 0));
                if self.debug_rainbow {
                    let color = RAINBOW_COLORS[self.rainbow_index % RAINBOW_COLORS.len()];
                    parts.push(bg_color(color));
                    self.rainbow_index += 1;
                }
                parts.push(next_lines[y].clone());
                if !self.line_full_width(next, y, w) {
                    parts.push(format!("{}K", CSI));
                }
            }
        }

        parts.push(RESET.to_string());
        if self.cursor_visible {
            parts.push(CURSOR_SHOW.to_string());
        }
        parts.push(SYNC_END.to_string());

        let output = parts.concat();
        self.prev_lines = next_lines;
        self.swap_prev_buffer(next);

        DiffResult {
            output,
            changed_lines: actual_changed,
            total_lines: h,
        }
    }

    fn render_changed_cells(
        &self,
        next: &ScreenBuffer,
        prev: &ScreenBuffer,
        y: usize,
        w: usize,
        row_links: Option<&[LinkRange]>,
        parts: &mut Vec<String>,
        debug_rainbow_color: Option<i32>,
    ) {
        let mut runs: Vec<CellRun> = Vec::new();
        let mut run_start: Option<usize> = None;

        let n_row = next.get_row_raw(y);
        let p_row = prev.get_row_raw(y);

        for x in 0..w {
            let changed = if let (Some(nr), Some(pr)) = (&n_row, &p_row) {
                let ni = nr.base + x;
                let pi = pr.base + x;
                nr.codes[ni] != pr.codes[pi]
                    || nr.fgs[ni] != pr.fgs[pi]
                    || nr.bgs[ni] != pr.bgs[pi]
                    || nr.attrs[ni] != pr.attrs[pi]
                    || nr.ul_colors[ni] != pr.ul_colors[pi]
            } else {
                next.get_char(x, y) != prev.get_char(x, y)
                    || next.get_fg(x, y) != prev.get_fg(x, y)
                    || next.get_bg(x, y) != prev.get_bg(x, y)
                    || next.get_attrs(x, y) != prev.get_attrs(x, y)
                    || next.get_ul_color(x, y) != prev.get_ul_color(x, y)
            };

            if changed {
                if run_start.is_none() {
                    run_start = Some(x);
                }
            } else if let Some(rs) = run_start {
                runs.push(CellRun {
                    start_x: rs,
                    end_x: x,
                });
                run_start = None;
            }
        }
        if let Some(rs) = run_start {
            runs.push(CellRun {
                start_x: rs,
                end_x: w,
            });
        }

        if runs.is_empty() {
            return;
        }

        const GAP_MERGE_THRESHOLD: usize = 4;
        let mut merged: Vec<CellRun> = vec![CellRun {
            start_x: runs[0].start_x,
            end_x: runs[0].end_x,
        }];
        for i in 1..runs.len() {
            let last = merged.last_mut().unwrap();
            let curr = &runs[i];
            if curr.start_x.saturating_sub(last.end_x) <= GAP_MERGE_THRESHOLD {
                last.end_x = curr.end_x;
            } else {
                merged.push(CellRun {
                    start_x: curr.start_x,
                    end_x: curr.end_x,
                });
            }
        }

        if let Some(links) = row_links {
            if !links.is_empty() {
                let has_overlapping_link = links.iter().any(|link| {
                    link.x2 > merged[0].start_x && link.x1 < merged.last().unwrap().end_x
                });
                if has_overlapping_link {
                    parts.push(cursor_to(y, 0));
                    if let Some(dc) = debug_rainbow_color {
                        parts.push(bg_color(dc));
                    }
                    parts.push(self.render_line(next, y, w, Some(links)));
                    if !self.line_full_width(next, y, w) {
                        parts.push(format!("{}K", CSI));
                    }
                    return;
                }
            }
        }

        for run in &merged {
            parts.push(cursor_to(y, run.start_x));
            if let Some(dc) = debug_rainbow_color {
                parts.push(bg_color(dc));
            }

            let mut cur_fg = DEFAULT_COLOR;
            let mut cur_bg = debug_rainbow_color.unwrap_or(DEFAULT_COLOR);
            let mut cur_attrs = Attr::NONE;
            let mut cur_ul_color = DEFAULT_COLOR;

            for x in run.start_x..run.end_x {
                let ch = next.get_char(x, y);
                let fg = next.get_fg(x, y);
                let bg = next.get_bg(x, y);
                let attrs = next.get_attrs(x, y);
                let ul_color = next.get_ul_color(x, y);

                if ch == WIDE_CHAR_PLACEHOLDER {
                    continue;
                }

                if fg != cur_fg || bg != cur_bg || attrs != cur_attrs || ul_color != cur_ul_color {
                    if ul_color != cur_ul_color {
                        parts.push(full_sgr(fg, bg, attrs, ul_color));
                    } else {
                        let sgr = diff_sgr(cur_fg, cur_bg, cur_attrs, fg, bg, attrs);
                        if !sgr.is_empty() {
                            parts.push(sgr);
                        }
                    }
                    cur_fg = fg;
                    cur_bg = bg;
                    cur_attrs = attrs;
                    cur_ul_color = ul_color;
                }

                parts.push(ch.to_string());
            }

            if cur_fg != DEFAULT_COLOR
                || cur_bg != DEFAULT_COLOR
                || cur_attrs != Attr::NONE
                || cur_ul_color != DEFAULT_COLOR
            {
                parts.push(RESET.to_string());
            }

            if run.end_x >= w && !self.line_full_width(next, y, w) {
                parts.push(format!("{}K", CSI));
            }
        }
    }

    fn line_full_width(&self, buf: &ScreenBuffer, y: usize, w: usize) -> bool {
        if w == 0 {
            return false;
        }
        if let Some(row) = buf.get_row_raw(y) {
            let i = row.base + w - 1;
            row.codes[i] != 0x20
                || row.fgs[i] != DEFAULT_COLOR
                || row.bgs[i] != DEFAULT_COLOR
                || row.attrs[i] != Attr::NONE
                || row.ul_colors[i] != DEFAULT_COLOR
        } else {
            false
        }
    }

    fn render_line(
        &self,
        buf: &ScreenBuffer,
        y: usize,
        w: usize,
        row_links: Option<&[LinkRange]>,
    ) -> String {
        if y >= buf.height {
            return String::new();
        }

        let row = match buf.get_row_raw(y) {
            Some(r) => r,
            None => return String::new(),
        };

        let mut parts: Vec<String> = Vec::new();
        let mut cur_fg = DEFAULT_COLOR;
        let mut cur_bg = DEFAULT_COLOR;
        let mut cur_attrs = Attr::NONE;
        let mut cur_ul_color = DEFAULT_COLOR;
        let mut needs_reset = false;
        let mut in_link = false;

        let mut last = 0;
        for x in (0..w).rev() {
            let i = row.base + x;
            if row.codes[i] != 0x20
                || row.fgs[i] != DEFAULT_COLOR
                || row.bgs[i] != DEFAULT_COLOR
                || row.attrs[i] != Attr::NONE
                || row.ul_colors[i] != DEFAULT_COLOR
            {
                last = x + 1;
                break;
            }
        }

        for x in 0..last {
            let i = row.base + x;
            let code = row.codes[i];
            if code == 0 {
                continue;
            }
            let c_char = if code == 0x20 {
                " ".to_string()
            } else {
                char::from_u32(code).unwrap_or(' ').to_string()
            };

            if let Some(links) = row_links {
                if in_link {
                    let active_link = links.iter().find(|l| x >= l.x1 && x < l.x2);
                    if active_link.is_none() {
                        parts.push("\x1b]8;;\x1b\\".to_string());
                        in_link = false;
                    }
                }
                if !in_link {
                    let link = links.iter().find(|l| x >= l.x1 && x < l.x2);
                    if let Some(link) = link {
                        parts.push(format!("\x1b]8;;{}\x1b\\", link.url));
                        in_link = true;
                    }
                }
            }

            let c_fg = row.fgs[i];
            let c_bg = row.bgs[i];
            let c_attrs = row.attrs[i];
            let c_ul_color = row.ul_colors[i];

            if c_fg != cur_fg
                || c_bg != cur_bg
                || c_attrs != cur_attrs
                || c_ul_color != cur_ul_color
            {
                if c_ul_color != cur_ul_color {
                    parts.push(full_sgr(c_fg, c_bg, c_attrs, c_ul_color));
                } else {
                    let sgr = diff_sgr(cur_fg, cur_bg, cur_attrs, c_fg, c_bg, c_attrs);
                    if !sgr.is_empty() {
                        parts.push(sgr);
                    }
                }
                cur_fg = c_fg;
                cur_bg = c_bg;
                cur_attrs = c_attrs;
                cur_ul_color = c_ul_color;
                needs_reset = cur_fg != DEFAULT_COLOR
                    || cur_bg != DEFAULT_COLOR
                    || cur_attrs != Attr::NONE
                    || cur_ul_color != DEFAULT_COLOR;
            }

            parts.push(c_char);
        }

        if in_link {
            parts.push("\x1b]8;;\x1b\\".to_string());
        }

        if needs_reset {
            parts.push(RESET.to_string());
        }

        parts.concat()
    }

    fn try_scroll_region(&self, ctx: &RenderContext, next: &ScreenBuffer) -> Option<String> {
        let prev = &ctx.prev_scroll_view_states;
        let curr = &ctx.scroll_view_states;

        if prev.is_empty() || curr.is_empty() {
            return None;
        }

        let mut scrolled: Option<(&ScrollViewFrame, &ScrollViewFrame)> = None;

        for (id, curr_state) in curr.iter() {
            if let Some(prev_state) = prev.get(id) {
                if curr_state.scroll_top != prev_state.scroll_top {
                    if scrolled.is_some() {
                        return None;
                    }
                    scrolled = Some((prev_state, curr_state));
                }
            }
        }

        let (ps, cs) = scrolled?;

        let delta = cs.scroll_top as isize - ps.scroll_top as isize;
        let abs_delta = delta.unsigned_abs();

        if abs_delta > 5 || abs_delta == 0 {
            return None;
        }

        if cs.screen_x1 != 0 || cs.screen_x2 != next.width {
            return None;
        }

        let mut parts: Vec<String> = Vec::new();

        parts.push(format!("\x1b[{};{}r", cs.screen_y1 + 1, cs.screen_y2 + 1));

        if delta > 0 {
            parts.push(format!("\x1b[{}S", abs_delta));
        } else {
            parts.push(format!("\x1b[{}T", abs_delta));
        }

        parts.push("\x1b[r".to_string());

        if delta > 0 {
            for i in 0..abs_delta {
                let y = cs.screen_y2 - abs_delta + 1 + i;
                if y < next.height {
                    let line = self.render_line(next, y, next.width, None);
                    parts.push(format!("\x1b[{};1H", y + 1));
                    parts.push(line);
                }
            }
        } else {
            for i in 0..abs_delta {
                let y = cs.screen_y1 + i;
                if y < next.height {
                    let line = self.render_line(next, y, next.width, None);
                    parts.push(format!("\x1b[{};1H", y + 1));
                    parts.push(line);
                }
            }
        }

        if let Some(prev_buf) = &self.prev_buffer {
            for y in cs.screen_y1..=cs.screen_y2 {
                let scrollbar_x = cs.screen_x2.saturating_sub(1);
                if scrollbar_x < next.width {
                    let prev_char = prev_buf.get_char(scrollbar_x, y);
                    let prev_fg = prev_buf.get_fg(scrollbar_x, y);
                    let char = next.get_char(scrollbar_x, y);
                    let fg = next.get_fg(scrollbar_x, y);
                    if char != prev_char
                        || fg != prev_fg
                        || next.get_bg(scrollbar_x, y) != prev_buf.get_bg(scrollbar_x, y)
                        || next.get_attrs(scrollbar_x, y) != prev_buf.get_attrs(scrollbar_x, y)
                    {
                        parts.push(format!("\x1b[{};{}H", y + 1, scrollbar_x + 1));
                        parts.push(self.format_cell(next, scrollbar_x, y));
                    }
                }
            }
        }

        Some(parts.concat())
    }

    fn format_cell(&self, buf: &ScreenBuffer, x: usize, y: usize) -> String {
        let fg = buf.get_fg(x, y);
        let bg = buf.get_bg(x, y);
        let attrs = buf.get_attrs(x, y);
        let ul_color = buf.get_ul_color(x, y);
        let ch = buf.get_char(x, y);
        format!("{}{}{}", full_sgr(fg, bg, attrs, ul_color), ch, RESET)
    }

    pub fn invalidate(&mut self) {
        self.prev_lines.clear();
        self.prev_buffer = None;
        self.buffer_a = None;
        self.buffer_b = None;
    }

    pub fn resize(&mut self, _w: usize, _h: usize) {
        self.prev_lines.clear();
        self.prev_buffer = None;
        self.buffer_a = None;
        self.buffer_b = None;
    }

    pub fn set_cursor_visible(&mut self, v: bool) {
        self.cursor_visible = v;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_diff_renderer_initial_render() {
        let mut renderer = DiffRenderer::new(80, 24);
        let mut buf = ScreenBuffer::new(80, 24);
        buf.write_string(0, 0, "Hello, world!", 0, 0, Attr::NONE, 80, DEFAULT_COLOR);

        let result = renderer.render(&buf, &[], None);
        assert!(result.changed_lines > 0);
        assert!(!result.output.is_empty());
    }

    #[test]
    fn test_diff_renderer_no_change() {
        let mut renderer = DiffRenderer::new(80, 24);
        let mut buf = ScreenBuffer::new(80, 24);
        buf.write_string(0, 0, "Hello, world!", 0, 0, Attr::NONE, 80, DEFAULT_COLOR);

        renderer.render(&buf, &[], None);
        let result = renderer.render(&buf, &[], None);
        assert_eq!(result.changed_lines, 0);
        assert!(result.output.is_empty());
    }

    #[test]
    fn test_diff_renderer_single_cell_change() {
        let mut renderer = DiffRenderer::new(80, 24);
        let mut buf = ScreenBuffer::new(80, 24);
        buf.write_string(0, 0, "Hello, world!", 0, 0, Attr::NONE, 80, DEFAULT_COLOR);

        renderer.render(&buf, &[], None);
        buf.write_string(0, 0, "X", 0, 0, Attr::NONE, 80, DEFAULT_COLOR);

        let result = renderer.render(&buf, &[], None);
        assert!(result.changed_lines > 0);
    }
}
