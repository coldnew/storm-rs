//! Flat-packed ScreenBuffer with typed arrays and damage tracking.
//! Zero per-cell GC pressure — all contiguous arrays.

use crate::core::types::{Cell, DEFAULT_COLOR, SPACE, WIDE_CHAR_PLACEHOLDER};
use crate::core::unicode::char_width;

/// View into a single row's raw data arrays.
pub struct RowView<'a> {
    pub codes: &'a [u32],
    pub fgs: &'a [i32],
    pub bgs: &'a [i32],
    pub attrs: &'a [u8],
    pub ul_colors: &'a [i32],
    pub base: usize,
}

/// Flat packed screen buffer using contiguous arrays.
#[derive(Clone)]
pub struct ScreenBuffer {
    pub width: usize,
    pub height: usize,
    codes: Vec<u32>,
    fgs: Vec<i32>,
    bgs: Vec<i32>,
    attrs: Vec<u8>,
    ul_colors: Vec<i32>,
    painted_rows: Vec<u8>,
    prev_painted_rows: Vec<u8>,
    damage_x1: usize,
    damage_y1: usize,
    damage_x2: usize,
    damage_y2: usize,
    has_damage: bool,
    row_dmg_x1: Vec<u16>,
    row_dmg_x2: Vec<u16>,
}

impl std::fmt::Debug for ScreenBuffer {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("ScreenBuffer")
            .field("width", &self.width)
            .field("height", &self.height)
            .finish()
    }
}

impl ScreenBuffer {
    pub fn new(width: usize, height: usize) -> Self {
        let size = width * height;
        let buf = Self {
            width,
            height,
            codes: vec![SPACE; size],
            fgs: vec![DEFAULT_COLOR; size],
            bgs: vec![DEFAULT_COLOR; size],
            attrs: vec![0; size],
            ul_colors: vec![DEFAULT_COLOR; size],
            painted_rows: vec![0; height],
            prev_painted_rows: vec![0; height],
            damage_x1: 0,
            damage_y1: 0,
            damage_x2: 0,
            damage_y2: 0,
            has_damage: false,
            row_dmg_x1: vec![width as u16; height],
            row_dmg_x2: vec![0; height],
        };
        buf
    }

    #[inline]
    fn idx(&self, x: usize, y: usize) -> usize {
        y * self.width + x
    }

    pub fn get_cell(&self, x: usize, y: usize) -> Cell {
        if x >= self.width || y >= self.height {
            return Cell::empty();
        }
        let i = self.idx(x, y);
        let code = self.codes[i];
        Cell {
            char_code: if code == SPACE {
                ' ' as u32
            } else if code == 0 {
                WIDE_CHAR_PLACEHOLDER as u32
            } else {
                code
            },
            fg: self.fgs[i],
            bg: self.bgs[i],
            attrs: self.attrs[i],
            ul_color: self.ul_colors[i],
        }
    }

    pub fn get_char(&self, x: usize, y: usize) -> char {
        if x >= self.width || y >= self.height {
            return ' ';
        }
        let code = self.codes[self.idx(x, y)];
        if code == SPACE {
            ' '
        } else if code == 0 {
            WIDE_CHAR_PLACEHOLDER
        } else {
            char::from_u32(code).unwrap_or(' ')
        }
    }

    pub fn get_code(&self, x: usize, y: usize) -> u32 {
        if x >= self.width || y >= self.height {
            return SPACE;
        }
        self.codes[self.idx(x, y)]
    }

    pub fn get_fg(&self, x: usize, y: usize) -> i32 {
        if x >= self.width || y >= self.height {
            return DEFAULT_COLOR;
        }
        self.fgs[self.idx(x, y)]
    }

    pub fn get_bg(&self, x: usize, y: usize) -> i32 {
        if x >= self.width || y >= self.height {
            return DEFAULT_COLOR;
        }
        self.bgs[self.idx(x, y)]
    }

    pub fn get_attrs(&self, x: usize, y: usize) -> u8 {
        if x >= self.width || y >= self.height {
            return 0;
        }
        self.attrs[self.idx(x, y)]
    }

    pub fn get_ul_color(&self, x: usize, y: usize) -> i32 {
        if x >= self.width || y >= self.height {
            return DEFAULT_COLOR;
        }
        self.ul_colors[self.idx(x, y)]
    }

    pub fn set_cell(&mut self, x: usize, y: usize, cell: &Cell) {
        self.set_cell_direct(
            x,
            y,
            cell.char_code,
            cell.fg,
            cell.bg,
            cell.attrs,
            cell.ul_color,
        );
    }

    pub fn set_cell_direct(
        &mut self,
        x: usize,
        y: usize,
        char_code: u32,
        fg: i32,
        bg: i32,
        attrs: u8,
        ul_color: i32,
    ) {
        if x >= self.width || y >= self.height {
            return;
        }
        let i = self.idx(x, y);
        self.codes[i] = char_code;
        self.fgs[i] = fg;
        self.bgs[i] = bg;
        self.attrs[i] = attrs;
        self.ul_colors[i] = ul_color;
        self.painted_rows[y] = 1;
        if x < self.row_dmg_x1[y] as usize {
            self.row_dmg_x1[y] = x as u16;
        }
        if x + 1 > self.row_dmg_x2[y] as usize {
            self.row_dmg_x2[y] = (x + 1) as u16;
        }
        self.expand_damage(x, y, x + 1, y + 1);
    }

    fn expand_damage(&mut self, x1: usize, y1: usize, x2: usize, y2: usize) {
        if !self.has_damage {
            self.damage_x1 = x1;
            self.damage_y1 = y1;
            self.damage_x2 = x2;
            self.damage_y2 = y2;
            self.has_damage = true;
        } else {
            if x1 < self.damage_x1 {
                self.damage_x1 = x1;
            }
            if y1 < self.damage_y1 {
                self.damage_y1 = y1;
            }
            if x2 > self.damage_x2 {
                self.damage_x2 = x2;
            }
            if y2 > self.damage_y2 {
                self.damage_y2 = y2;
            }
        }
    }

    pub fn write_string(
        &mut self,
        x: isize,
        y: isize,
        text: &str,
        fg: i32,
        bg: i32,
        attrs: u8,
        clip_right: usize,
        ul_color: i32,
    ) -> isize {
        let y = y as usize;
        if y >= self.height {
            return 0;
        }
        let w = self.width;
        self.painted_rows[y] = 1;
        let x_start = x.max(0) as usize;
        self.expand_damage(x_start, y, w, y + 1);

        let x = x as isize;
        let mut col = x;

        for ch in text.chars() {
            if col >= clip_right as isize {
                break;
            }
            let cw = char_width(ch) as isize;
            if cw == 0 {
                continue;
            }
            if col >= 0 {
                let cx = col as usize;
                if cx < w {
                    if cw == 2 && cx + 1 >= w {
                        col += cw;
                        continue;
                    }
                    let idx = self.idx(cx, y);
                    self.codes[idx] = ch as u32;
                    self.fgs[idx] = fg;
                    self.bgs[idx] = bg;
                    self.attrs[idx] = attrs;
                    self.ul_colors[idx] = ul_color;
                    if cw == 2 {
                        let n_idx = idx + 1;
                        self.codes[n_idx] = 0;
                        self.fgs[n_idx] = fg;
                        self.bgs[n_idx] = bg;
                        self.attrs[n_idx] = attrs;
                        self.ul_colors[n_idx] = ul_color;
                    }
                }
            }
            col += cw;
        }

        let wx1 = x_start;
        if wx1 < self.row_dmg_x1[y] as usize {
            self.row_dmg_x1[y] = wx1 as u16;
        }
        let end_col = (col as usize).min(w);
        if end_col > self.row_dmg_x2[y] as usize {
            self.row_dmg_x2[y] = end_col as u16;
        }
        (col - x).max(0)
    }

    pub fn fill(
        &mut self,
        rx: isize,
        ry: isize,
        rw: usize,
        rh: usize,
        ch: char,
        fg: i32,
        bg: i32,
        attrs: u8,
        ul_color: i32,
    ) {
        let x1 = rx.max(0) as usize;
        let y1 = ry.max(0) as usize;
        let x2 = (rx as usize + rw).min(self.width);
        let y2 = (ry as usize + rh).min(self.height);
        self.expand_damage(x1, y1, x2, y2);
        let char_code = ch as u32;
        for y in y1..y2 {
            let row_base = y * self.width;
            self.painted_rows[y] = 1;
            for x in x1..x2 {
                let i = row_base + x;
                self.codes[i] = char_code;
                self.fgs[i] = fg;
                self.bgs[i] = bg;
                self.attrs[i] = attrs;
                self.ul_colors[i] = ul_color;
            }
        }
    }

    pub fn blit(
        &mut self,
        src: &ScreenBuffer,
        src_x: isize,
        src_y: isize,
        src_w: usize,
        src_h: usize,
        dst_x: isize,
        dst_y: isize,
    ) {
        for dy in 0..src_h {
            let sy = (src_y as isize + dy as isize) as isize;
            let ty = dst_y as isize + dy as isize;
            if sy < 0 || sy >= src.height as isize || ty < 0 || ty >= self.height as isize {
                continue;
            }
            let sy = sy as usize;
            let ty = ty as usize;
            for dx in 0..src_w {
                let sx = (src_x as isize + dx as isize) as isize;
                let tx = dst_x as isize + dx as isize;
                if sx < 0 || sx >= src.width as isize || tx < 0 || tx >= self.width as isize {
                    continue;
                }
                let sx = sx as usize;
                let tx = tx as usize;
                let si = sy * src.width + sx;
                let di = ty * self.width + tx;
                self.codes[di] = src.codes[si];
                self.fgs[di] = src.fgs[si];
                self.bgs[di] = src.bgs[si];
                self.attrs[di] = src.attrs[si];
                self.ul_colors[di] = src.ul_colors[si];
            }
            self.painted_rows[ty] = 1;
        }
    }

    pub fn clear(&mut self) {
        self.codes.fill(SPACE);
        self.fgs.fill(DEFAULT_COLOR);
        self.bgs.fill(DEFAULT_COLOR);
        self.attrs.fill(0);
        self.ul_colors.fill(DEFAULT_COLOR);
        self.prev_painted_rows.copy_from_slice(&self.painted_rows);
        self.painted_rows.fill(1);
        self.has_damage = false;
        self.row_dmg_x1.fill(self.width as u16);
        self.row_dmg_x2.fill(0);
    }

    pub fn clear_painted_rows(&mut self) {
        let w = self.width;
        self.prev_painted_rows.copy_from_slice(&self.painted_rows);
        self.painted_rows.fill(0);
        self.has_damage = false;
        self.row_dmg_x1.fill(w as u16);
        self.row_dmg_x2.fill(0);

        let painted_count = self.prev_painted_rows.iter().filter(|&&b| b != 0).count();
        if painted_count > self.height * 6 / 10 {
            self.codes.fill(SPACE);
            self.fgs.fill(DEFAULT_COLOR);
            self.bgs.fill(DEFAULT_COLOR);
            self.attrs.fill(0);
            self.ul_colors.fill(DEFAULT_COLOR);
            self.painted_rows.fill(1);
            self.row_dmg_x1.fill(0);
            self.row_dmg_x2.fill(w as u16);
            return;
        }

        for y in 0..self.height {
            if self.prev_painted_rows[y] != 0 {
                let base = y * w;
                for x in 0..w {
                    let i = base + x;
                    self.codes[i] = SPACE;
                    self.fgs[i] = DEFAULT_COLOR;
                    self.bgs[i] = DEFAULT_COLOR;
                    self.attrs[i] = 0;
                    self.ul_colors[i] = DEFAULT_COLOR;
                }
                self.painted_rows[y] = 1;
                self.row_dmg_x1[y] = 0;
                self.row_dmg_x2[y] = w as u16;
            }
        }
    }

    pub fn reset_paint_tracking(&mut self) {
        self.prev_painted_rows.copy_from_slice(&self.painted_rows);
        self.painted_rows.fill(0);
        self.has_damage = false;
        self.row_dmg_x1.fill(self.width as u16);
        self.row_dmg_x2.fill(0);
    }

    pub fn was_row_painted(&self, y: usize) -> bool {
        y < self.height && self.painted_rows[y] != 0
    }

    pub fn get_damage_rect(&self) -> Option<(usize, usize, usize, usize)> {
        if self.has_damage {
            Some((
                self.damage_x1,
                self.damage_y1,
                self.damage_x2,
                self.damage_y2,
            ))
        } else {
            None
        }
    }

    pub fn is_row_damaged(&self, y: usize) -> bool {
        self.has_damage && y >= self.damage_y1 && y < self.damage_y2
    }

    pub fn get_row_damage(&self, y: usize) -> Option<(usize, usize)> {
        if y >= self.height {
            return None;
        }
        let x1 = self.row_dmg_x1[y] as usize;
        let x2 = self.row_dmg_x2[y] as usize;
        if x1 < x2 {
            Some((x1, x2))
        } else {
            None
        }
    }

    pub fn row_equals(&self, other: &ScreenBuffer, y: usize) -> bool {
        if self.width != other.width || y >= self.height || y >= other.height {
            return false;
        }
        let base = y * self.width;
        let end = base + self.width;
        for i in base..end {
            if self.codes[i] != other.codes[i]
                || self.fgs[i] != other.fgs[i]
                || self.bgs[i] != other.bgs[i]
                || self.attrs[i] != other.attrs[i]
                || self.ul_colors[i] != other.ul_colors[i]
            {
                return false;
            }
        }
        true
    }

    pub fn resize(&mut self, new_width: usize, new_height: usize) {
        let new_size = new_width * new_height;
        let mut new_codes = vec![SPACE; new_size];
        let mut new_fgs = vec![DEFAULT_COLOR; new_size];
        let mut new_bgs = vec![DEFAULT_COLOR; new_size];
        let mut new_attrs = vec![0; new_size];
        let mut new_ul_colors = vec![DEFAULT_COLOR; new_size];

        let copy_w = self.width.min(new_width);
        let copy_h = self.height.min(new_height);
        for y in 0..copy_h {
            let old_base = y * self.width;
            let new_base = y * new_width;
            new_codes[new_base..new_base + copy_w]
                .copy_from_slice(&self.codes[old_base..old_base + copy_w]);
            new_fgs[new_base..new_base + copy_w]
                .copy_from_slice(&self.fgs[old_base..old_base + copy_w]);
            new_bgs[new_base..new_base + copy_w]
                .copy_from_slice(&self.bgs[old_base..old_base + copy_w]);
            new_attrs[new_base..new_base + copy_w]
                .copy_from_slice(&self.attrs[old_base..old_base + copy_w]);
            new_ul_colors[new_base..new_base + copy_w]
                .copy_from_slice(&self.ul_colors[old_base..old_base + copy_w]);
        }

        self.width = new_width;
        self.height = new_height;
        self.codes = new_codes;
        self.fgs = new_fgs;
        self.bgs = new_bgs;
        self.attrs = new_attrs;
        self.ul_colors = new_ul_colors;
        self.painted_rows = vec![0; new_height];
        self.prev_painted_rows = vec![0; new_height];
        self.row_dmg_x1 = vec![new_width as u16; new_height];
        self.row_dmg_x2 = vec![0; new_height];
    }

    pub fn get_row_raw(&self, y: usize) -> Option<RowView<'_>> {
        if y >= self.height {
            return None;
        }
        Some(RowView {
            codes: &self.codes,
            fgs: &self.fgs,
            bgs: &self.bgs,
            attrs: &self.attrs,
            ul_colors: &self.ul_colors,
            base: y * self.width,
        })
    }

    pub fn copy_from(&mut self, src: &ScreenBuffer) {
        if src.width != self.width || src.height != self.height {
            return;
        }
        self.codes.copy_from_slice(&src.codes);
        self.fgs.copy_from_slice(&src.fgs);
        self.bgs.copy_from_slice(&src.bgs);
        self.attrs.copy_from_slice(&src.attrs);
        self.ul_colors.copy_from_slice(&src.ul_colors);
    }

    /// Copy only painted rows from src (60% threshold optimization matching TS).
    /// Falls back to full copy if too many rows are painted.
    pub fn copy_painted_rows_from(&mut self, src: &ScreenBuffer) {
        if src.width != self.width || src.height != self.height {
            return;
        }
        let painted_count = src.painted_rows.iter().filter(|&&p| p != 0).count();
        let threshold = (self.height * 6) / 10;
        if painted_count > threshold {
            self.codes.copy_from_slice(&src.codes);
            self.fgs.copy_from_slice(&src.fgs);
            self.bgs.copy_from_slice(&src.bgs);
            self.attrs.copy_from_slice(&src.attrs);
            self.ul_colors.copy_from_slice(&src.ul_colors);
        } else {
            for y in 0..self.height {
                if src.painted_rows[y] != 0 {
                    let start = y * self.width;
                    let end = start + self.width;
                    self.codes[start..end].copy_from_slice(&src.codes[start..end]);
                    self.fgs[start..end].copy_from_slice(&src.fgs[start..end]);
                    self.bgs[start..end].copy_from_slice(&src.bgs[start..end]);
                    self.attrs[start..end].copy_from_slice(&src.attrs[start..end]);
                    self.ul_colors[start..end].copy_from_slice(&src.ul_colors[start..end]);
                }
            }
        }
    }

    pub fn clone(&self) -> Self {
        Self {
            width: self.width,
            height: self.height,
            codes: self.codes.clone(),
            fgs: self.fgs.clone(),
            bgs: self.bgs.clone(),
            attrs: self.attrs.clone(),
            ul_colors: self.ul_colors.clone(),
            painted_rows: vec![0; self.height],
            prev_painted_rows: vec![0; self.height],
            damage_x1: 0,
            damage_y1: 0,
            damage_x2: 0,
            damage_y2: 0,
            has_damage: false,
            row_dmg_x1: vec![self.width as u16; self.height],
            row_dmg_x2: vec![0; self.height],
        }
    }

    pub fn equals(&self, other: &ScreenBuffer) -> bool {
        if self.width != other.width || self.height != other.height {
            return false;
        }
        let size = self.width * self.height;
        for i in 0..size {
            if self.codes[i] != other.codes[i]
                || self.fgs[i] != other.fgs[i]
                || self.bgs[i] != other.bgs[i]
                || self.attrs[i] != other.attrs[i]
                || self.ul_colors[i] != other.ul_colors[i]
            {
                return false;
            }
        }
        true
    }
}
