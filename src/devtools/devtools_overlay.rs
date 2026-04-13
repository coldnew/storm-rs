//! DevTools overlay — a polished debug panel rendered at the bottom of the screen.

use super::event_logger::{EventKind, LoggedEvent};
use super::inspector::InspectorNode;
use super::performance_monitor::PerformanceMetrics;
use crate::core::buffer::ScreenBuffer;
use crate::core::types::{Attr, Cell, DEFAULT_COLOR};

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum DevToolsPanel {
    Tree,
    Styles,
    Performance,
    Events,
}

#[derive(Debug, Clone)]
pub struct DevToolsOverlayOptions {
    pub panel_height: usize,
    pub initial_panel: DevToolsPanel,
}

impl Default for DevToolsOverlayOptions {
    fn default() -> Self {
        Self {
            panel_height: 12,
            initial_panel: DevToolsPanel::Tree,
        }
    }
}

struct TreeEntry {
    tag: String,
    depth: usize,
    has_children: bool,
    collapsed: bool,
    label: String,
    width: usize,
    height: usize,
    x: usize,
    y: usize,
    child_count: usize,
}

const COL_BRAND: i32 = 0x0182_AAFF;
const COL_BRAND_LT: i32 = 0x01B4_D5FF;
const COL_TEXT_PRI: i32 = 0x01D4_D4D4;
const COL_TEXT_SEC: i32 = 0x0180_8080;
const COL_TEXT_DIM: i32 = 0x0154_5454;
const COL_SURF_BASE: i32 = 0x011A_1A2E;
const COL_SURF_RAISED: i32 = 0x0121_2135;
const COL_SURF_OVERLAY: i32 = 0x011C_1C2E;
const COL_SURF_HL: i32 = 0x012A_2A40;
const COL_DIVIDER: i32 = 0x0133_3344;
const COL_SUCCESS: i32 = 0x014E_C9B0;
const COL_WARNING: i32 = 0x01FF_CB6B;
const COL_ERROR: i32 = 0x01FF_5370;

fn write_str(
    buf: &mut ScreenBuffer,
    x: usize,
    y: usize,
    text: &str,
    fg: i32,
    bg: i32,
    attrs: u8,
    max_width: Option<usize>,
) {
    let limit = max_width.unwrap_or(buf.width.saturating_sub(x));
    if x >= buf.width || y >= buf.height {
        return;
    }
    buf.write_string(
        x as isize,
        y as isize,
        text,
        fg,
        bg,
        attrs,
        x + limit,
        DEFAULT_COLOR,
    );
}

fn fill_row(buf: &mut ScreenBuffer, y: usize, x0: usize, x1: usize, fg: i32, bg: i32) {
    if y >= buf.height {
        return;
    }
    let end = x1.min(buf.width);
    for x in x0..end {
        let cell = Cell::new(' ' as u32, fg, bg, Attr::NONE, DEFAULT_COLOR);
        buf.set_cell(x, y, &cell);
    }
}

fn fill_region(
    buf: &mut ScreenBuffer,
    x0: usize,
    y0: usize,
    x1: usize,
    y1: usize,
    fg: i32,
    bg: i32,
) {
    for y in y0..y1.min(buf.height) {
        fill_row(buf, y, x0, x1, fg, bg);
    }
}

pub struct DevToolsOverlay {
    panel_height: usize,
    visible: bool,
    active_panel: DevToolsPanel,
    tree_entries: Vec<TreeEntry>,
    selected_idx: usize,
    tree_scroll_offset: usize,
    collapsed_ids: Vec<u64>,
    current_metrics: Option<PerformanceMetrics>,
    fps_history: Vec<u32>,
    current_events: Vec<LoggedEvent>,
}

impl DevToolsOverlay {
    pub fn new(options: DevToolsOverlayOptions) -> Self {
        Self {
            panel_height: options.panel_height,
            visible: false,
            active_panel: options.initial_panel,
            tree_entries: Vec::new(),
            selected_idx: 0,
            tree_scroll_offset: 0,
            collapsed_ids: Vec::new(),
            current_metrics: None,
            fps_history: Vec::with_capacity(60),
            current_events: Vec::new(),
        }
    }

    pub fn toggle(&mut self) {
        self.visible = !self.visible;
    }

    pub fn is_visible(&self) -> bool {
        self.visible
    }

    pub fn set_panel(&mut self, panel: DevToolsPanel) {
        self.active_panel = panel;
    }

    pub fn get_panel(&self) -> DevToolsPanel {
        self.active_panel
    }

    pub fn select_next(&mut self) {
        if self.tree_entries.is_empty() {
            return;
        }
        self.selected_idx = (self.selected_idx + 1) % self.tree_entries.len();
    }

    pub fn select_prev(&mut self) {
        if self.tree_entries.is_empty() {
            return;
        }
        self.selected_idx =
            (self.selected_idx + self.tree_entries.len() - 1) % self.tree_entries.len();
    }

    pub fn toggle_collapse(&mut self) {
        if self.selected_idx >= self.tree_entries.len() {
            return;
        }
        let entry = &self.tree_entries[self.selected_idx];
        if !entry.has_children {
            return;
        }
        let tag = entry.tag.clone();
        let depth = entry.depth;
        let found = self.collapsed_ids.iter().position(|id| {
            let mut hasher = std::collections::hash_map::DefaultHasher::new();
            std::hash::Hash::hash_slice(tag.as_bytes(), &mut hasher);
            std::hash::Hash::hash(&depth, &mut hasher);
            *id == std::hash::Hasher::finish(&hasher)
        });
        if let Some(pos) = found {
            self.collapsed_ids.remove(pos);
        } else {
            let mut hasher = std::collections::hash_map::DefaultHasher::new();
            std::hash::Hash::hash_slice(tag.as_bytes(), &mut hasher);
            std::hash::Hash::hash(&depth, &mut hasher);
            self.collapsed_ids.push(std::hash::Hasher::finish(&hasher));
        }
    }

    pub fn select_next_panel(&mut self) {
        self.active_panel = match self.active_panel {
            DevToolsPanel::Tree => DevToolsPanel::Styles,
            DevToolsPanel::Styles => DevToolsPanel::Performance,
            DevToolsPanel::Performance => DevToolsPanel::Events,
            DevToolsPanel::Events => DevToolsPanel::Tree,
        };
    }

    pub fn select_prev_panel(&mut self) {
        self.active_panel = match self.active_panel {
            DevToolsPanel::Tree => DevToolsPanel::Events,
            DevToolsPanel::Styles => DevToolsPanel::Tree,
            DevToolsPanel::Performance => DevToolsPanel::Styles,
            DevToolsPanel::Events => DevToolsPanel::Performance,
        };
    }

    pub fn set_metrics(&mut self, metrics: PerformanceMetrics) {
        self.fps_history.push(metrics.avg_fps);
        if self.fps_history.len() > 60 {
            self.fps_history.remove(0);
        }
        self.current_metrics = Some(metrics);
    }

    pub fn set_events(&mut self, events: Vec<LoggedEvent>) {
        self.current_events = events;
    }

    pub fn update_tree(&mut self, nodes: &[InspectorNode]) {
        self.tree_entries.clear();
        for node in nodes {
            let has_children = node.child_count > 0;
            let collapsed = false;
            let mut parts = vec![node.tag.clone()];
            if node.width > 0 || node.height > 0 {
                parts.push(format!("{}x{}", node.width, node.height));
            }
            self.tree_entries.push(TreeEntry {
                tag: node.tag.clone(),
                depth: node.depth,
                has_children,
                collapsed,
                label: parts.join(" "),
                width: node.width,
                height: node.height,
                x: node.x,
                y: node.y,
                child_count: node.child_count,
            });
        }
        if !self.tree_entries.is_empty() && self.selected_idx >= self.tree_entries.len() {
            self.selected_idx = self.tree_entries.len() - 1;
        }
    }

    pub fn on_paint(&mut self, buffer: &mut ScreenBuffer) {
        if !self.visible {
            return;
        }
        let height = buffer.height;
        let width = buffer.width;
        if height < self.panel_height + 2 {
            return;
        }

        let panel_top = height - self.panel_height;
        let content_top = panel_top + 1;
        let content_height = self.panel_height - 1;

        fill_region(
            buffer,
            0,
            panel_top,
            width,
            height,
            COL_TEXT_PRI,
            COL_SURF_RAISED,
        );
        self.draw_chrome(buffer, panel_top, width);

        match self.active_panel {
            DevToolsPanel::Tree => {
                self.draw_tree_panel(buffer, content_top, content_height, width);
            }
            DevToolsPanel::Styles => {
                self.draw_styles_panel(buffer, content_top, content_height, width);
            }
            DevToolsPanel::Performance => {
                self.draw_perf_panel(buffer, content_top, content_height, width);
            }
            DevToolsPanel::Events => {
                self.draw_events_panel(buffer, content_top, content_height, width);
            }
        }
    }

    fn draw_chrome(&self, buf: &mut ScreenBuffer, panel_top: usize, panel_width: usize) {
        fill_row(
            buf,
            panel_top,
            0,
            panel_width,
            COL_TEXT_DIM,
            COL_SURF_OVERLAY,
        );
        for x in 0..panel_width.min(buf.width) {
            let ch = if x == 0 {
                '\u{252C}'
            } else if x == panel_width - 1 {
                '\u{252C}'
            } else {
                '\u{2500}'
            };
            let cell = Cell::new(
                ch as u32,
                COL_DIVIDER,
                COL_SURF_OVERLAY,
                Attr::NONE,
                DEFAULT_COLOR,
            );
            buf.set_cell(x, panel_top, &cell);
        }

        let title = " Storm DevTools ";
        write_str(
            buf,
            2,
            panel_top,
            title,
            COL_BRAND,
            COL_SURF_OVERLAY,
            Attr::BOLD,
            None,
        );

        let tabs = [
            ("Tree", DevToolsPanel::Tree),
            ("Styles", DevToolsPanel::Styles),
            ("Perf", DevToolsPanel::Performance),
            ("Events", DevToolsPanel::Events),
        ];

        let mut tab_x = 2 + title.len() + 1;
        for (label, id) in &tabs {
            let is_active = *id == self.active_panel;
            let tab_label = format!(" {} ", label);
            let tab_fg = if is_active {
                COL_SURF_BASE
            } else {
                COL_TEXT_SEC
            };
            let tab_bg = if is_active { COL_BRAND } else { COL_SURF_HL };
            let tab_attrs = if is_active { Attr::BOLD } else { Attr::NONE };
            write_str(
                buf, tab_x, panel_top, &tab_label, tab_fg, tab_bg, tab_attrs, None,
            );
            tab_x += tab_label.len() + 1;
        }
    }

    fn draw_tree_panel(
        &mut self,
        buf: &mut ScreenBuffer,
        content_top: usize,
        content_height: usize,
        panel_width: usize,
    ) {
        if self.tree_entries.is_empty() {
            write_str(
                buf,
                2,
                content_top,
                "No element tree available. Call update_tree().",
                COL_TEXT_DIM,
                COL_SURF_RAISED,
                Attr::NONE,
                None,
            );
            return;
        }

        if self.selected_idx < self.tree_scroll_offset {
            self.tree_scroll_offset = self.selected_idx;
        } else if self.selected_idx >= self.tree_scroll_offset + content_height {
            self.tree_scroll_offset = self.selected_idx - content_height + 1;
        }

        for row in 0..content_height {
            let entry_idx = self.tree_scroll_offset + row;
            let y = content_top + row;
            if entry_idx >= self.tree_entries.len() {
                break;
            }
            let entry = &self.tree_entries[entry_idx];
            let is_selected = entry_idx == self.selected_idx;

            let row_bg = if is_selected {
                COL_SURF_HL
            } else {
                COL_SURF_RAISED
            };
            fill_row(buf, y, 0, panel_width, COL_TEXT_PRI, row_bg);

            let indent = entry.depth * 2;
            let arrow = if entry.has_children {
                if entry.collapsed {
                    "\u{25B8} "
                } else {
                    "\u{25BE} "
                }
            } else {
                "  "
            };
            let prefix = format!("{}{}", " ".repeat(indent + 1), arrow);
            write_str(
                buf,
                0,
                y,
                &prefix,
                if entry.has_children {
                    COL_TEXT_SEC
                } else {
                    COL_TEXT_DIM
                },
                row_bg,
                Attr::NONE,
                None,
            );

            let label_x = prefix.len();
            let type_fg = if is_selected { COL_BRAND_LT } else { COL_BRAND };
            if let Some(space_idx) = entry.label.find(' ') {
                let type_part = &entry.label[..space_idx];
                let rest_part = &entry.label[space_idx..];
                write_str(
                    buf,
                    label_x,
                    y,
                    type_part,
                    type_fg,
                    row_bg,
                    Attr::BOLD,
                    None,
                );
                write_str(
                    buf,
                    label_x + type_part.len(),
                    y,
                    rest_part,
                    COL_TEXT_SEC,
                    row_bg,
                    Attr::NONE,
                    None,
                );
            } else {
                write_str(
                    buf,
                    label_x,
                    y,
                    &entry.label,
                    type_fg,
                    row_bg,
                    Attr::BOLD,
                    None,
                );
            }

            if entry.has_children {
                let count_str = format!(" {} ", entry.child_count);
                let count_x = panel_width.saturating_sub(count_str.len() + 1);
                if count_x > label_x + entry.label.len() {
                    write_str(
                        buf,
                        count_x,
                        y,
                        &count_str,
                        COL_TEXT_DIM,
                        row_bg,
                        Attr::NONE,
                        None,
                    );
                }
            }
        }

        if self.tree_entries.len() > content_height {
            let scroll_bar_x = panel_width - 1;
            let ratio = self.tree_scroll_offset as f64
                / (self.tree_entries.len() - content_height).max(1) as f64;
            let thumb_y = content_top + (ratio * (content_height - 1) as f64).round() as usize;
            for row in 0..content_height {
                let y = content_top + row;
                let is_thumb = y == thumb_y;
                let cell = Cell::new(
                    if is_thumb { '\u{2588}' } else { '\u{2591}' } as u32,
                    if is_thumb { COL_BRAND } else { COL_TEXT_DIM },
                    COL_SURF_RAISED,
                    Attr::NONE,
                    DEFAULT_COLOR,
                );
                buf.set_cell(scroll_bar_x, y, &cell);
            }
        }
    }

    fn draw_styles_panel(
        &self,
        buf: &mut ScreenBuffer,
        content_top: usize,
        content_height: usize,
        panel_width: usize,
    ) {
        if self.selected_idx >= self.tree_entries.len() {
            write_str(
                buf,
                2,
                content_top,
                "No element selected.",
                COL_TEXT_DIM,
                COL_SURF_RAISED,
                Attr::NONE,
                None,
            );
            return;
        }

        let entry = &self.tree_entries[self.selected_idx];
        let lines: Vec<(&str, String, Option<i32>)> = vec![
            ("Type", entry.tag.clone(), Some(COL_BRAND)),
            ("Position", format!("x={}  y={}", entry.x, entry.y), None),
            ("Size", format!("{} x {}", entry.width, entry.height), None),
            ("Children", format!("{}", entry.child_count), None),
        ];

        let label_width = lines.iter().map(|l| l.0.len()).max().unwrap_or(8) + 1;

        for row in 0..content_height.min(lines.len()) {
            let y = content_top + row;
            fill_row(buf, y, 0, panel_width, COL_TEXT_PRI, COL_SURF_RAISED);
            let line = &lines[row];
            write_str(
                buf,
                2,
                y,
                line.0,
                COL_TEXT_SEC,
                COL_SURF_RAISED,
                Attr::NONE,
                None,
            );
            let val_fg = line.2.unwrap_or(COL_TEXT_PRI);
            write_str(
                buf,
                2 + label_width + 1,
                y,
                &line.1,
                val_fg,
                COL_SURF_RAISED,
                Attr::NONE,
                None,
            );
        }
    }

    fn draw_perf_panel(
        &self,
        buf: &mut ScreenBuffer,
        content_top: usize,
        content_height: usize,
        panel_width: usize,
    ) {
        let m = match &self.current_metrics {
            Some(m) => m,
            None => {
                write_str(
                    buf,
                    2,
                    content_top,
                    "No metrics available. Call set_metrics().",
                    COL_TEXT_DIM,
                    COL_SURF_RAISED,
                    Attr::NONE,
                    None,
                );
                return;
            }
        };

        let half_w = panel_width / 2;

        if content_height > 0 {
            let y = content_top;
            fill_row(buf, y, 0, panel_width, COL_TEXT_PRI, COL_SURF_RAISED);
            let fps_label = " FPS: ";
            write_str(
                buf,
                1,
                y,
                fps_label,
                COL_TEXT_SEC,
                COL_SURF_RAISED,
                Attr::NONE,
                None,
            );
            let fps_val = format!("{}", m.avg_fps);
            let fps_fg = if m.avg_fps >= 30 {
                COL_SUCCESS
            } else if m.avg_fps >= 15 {
                COL_WARNING
            } else {
                COL_ERROR
            };
            write_str(
                buf,
                1 + fps_label.len(),
                y,
                &fps_val,
                fps_fg,
                COL_SURF_RAISED,
                Attr::BOLD,
                None,
            );

            let spark: String = self
                .fps_history
                .iter()
                .map(|&v| {
                    if v >= 50 {
                        '\u{2588}'
                    } else if v >= 30 {
                        '\u{2593}'
                    } else if v >= 15 {
                        '\u{2592}'
                    } else {
                        '\u{2591}'
                    }
                })
                .collect();
            let spark_display = &spark[spark
                .len()
                .saturating_sub(panel_width.saturating_sub(half_w + 4))..];
            write_str(
                buf,
                half_w,
                y,
                spark_display,
                COL_BRAND,
                COL_SURF_RAISED,
                Attr::NONE,
                None,
            );
        }

        if content_height > 1 {
            let y = content_top + 1;
            fill_row(buf, y, 0, panel_width, COL_TEXT_PRI, COL_SURF_RAISED);
            let paint_str = format!("Paint: {:.1}ms", m.last_paint_ms);
            let diff_str = format!("Diff: {:.1}ms", m.last_diff_ms);
            let flush_str = format!("Flush: {:.1}ms", m.last_flush_ms);
            write_str(
                buf,
                2,
                y,
                &paint_str,
                COL_TEXT_PRI,
                COL_SURF_RAISED,
                Attr::NONE,
                None,
            );
            write_str(
                buf,
                2 + paint_str.len() + 3,
                y,
                &diff_str,
                COL_TEXT_PRI,
                COL_SURF_RAISED,
                Attr::NONE,
                None,
            );
            write_str(
                buf,
                2 + paint_str.len() + 3 + diff_str.len() + 3,
                y,
                &flush_str,
                COL_TEXT_PRI,
                COL_SURF_RAISED,
                Attr::NONE,
                None,
            );
        }

        if content_height > 2 {
            let y = content_top + 2;
            fill_row(buf, y, 0, panel_width, COL_TEXT_PRI, COL_SURF_RAISED);
            let total_ms = m.last_paint_ms + m.last_diff_ms + m.last_flush_ms;
            let cell_pct = if m.total_cells > 0 {
                format!(
                    "{:.1}",
                    (m.cells_changed as f64 / m.total_cells as f64) * 100.0
                )
            } else {
                "0.0".to_string()
            };
            let cells_str = format!(
                "Cells changed: {}/{} ({}%)",
                m.cells_changed, m.total_cells, cell_pct
            );
            write_str(
                buf,
                2,
                y,
                &cells_str,
                COL_TEXT_PRI,
                COL_SURF_RAISED,
                Attr::NONE,
                None,
            );
            let total_str = format!("Total frame: {:.1}ms", total_ms);
            write_str(
                buf,
                half_w,
                y,
                &total_str,
                COL_TEXT_SEC,
                COL_SURF_RAISED,
                Attr::NONE,
                None,
            );
        }

        if content_height > 3 {
            let y = content_top + 3;
            fill_row(buf, y, 0, panel_width, COL_TEXT_PRI, COL_SURF_RAISED);
            let frames_str = format!("Frames rendered: {}", m.frame_count);
            write_str(
                buf,
                2,
                y,
                &frames_str,
                COL_TEXT_SEC,
                COL_SURF_RAISED,
                Attr::NONE,
                None,
            );
        }

        if content_height > 4 {
            let y = content_top + 4;
            fill_row(buf, y, 0, panel_width, COL_TEXT_PRI, COL_SURF_RAISED);
            let total_ms = m.last_paint_ms + m.last_diff_ms + m.last_flush_ms;
            let budget = 16.67;
            let bar_width = (panel_width.saturating_sub(20)).min(40);
            let filled = ((total_ms / budget) * bar_width as f64).round() as usize;
            let filled = filled.min(bar_width);

            write_str(
                buf,
                2,
                y,
                "Budget: ",
                COL_TEXT_SEC,
                COL_SURF_RAISED,
                Attr::NONE,
                None,
            );
            let bar_x = 10;
            for i in 0..bar_width {
                let is_filled = i < filled;
                let bar_fg = if total_ms <= budget {
                    COL_SUCCESS
                } else if total_ms <= budget * 2.0 {
                    COL_WARNING
                } else {
                    COL_ERROR
                };
                let cell = Cell::new(
                    if is_filled { '\u{2588}' } else { '\u{2591}' } as u32,
                    if is_filled { bar_fg } else { COL_TEXT_DIM },
                    COL_SURF_RAISED,
                    Attr::NONE,
                    DEFAULT_COLOR,
                );
                buf.set_cell(bar_x + i, y, &cell);
            }
            let pct_str = format!(" {:.0}%", (total_ms / budget) * 100.0);
            write_str(
                buf,
                bar_x + bar_width + 1,
                y,
                &pct_str,
                COL_TEXT_SEC,
                COL_SURF_RAISED,
                Attr::NONE,
                None,
            );
        }
    }

    fn draw_events_panel(
        &self,
        buf: &mut ScreenBuffer,
        content_top: usize,
        content_height: usize,
        panel_width: usize,
    ) {
        if self.current_events.is_empty() {
            write_str(
                buf,
                2,
                content_top,
                "No events logged yet.",
                COL_TEXT_DIM,
                COL_SURF_RAISED,
                Attr::NONE,
                None,
            );
            return;
        }

        if content_height > 0 {
            let y = content_top;
            fill_row(buf, y, 0, panel_width, COL_TEXT_PRI, COL_SURF_OVERLAY);
            write_str(
                buf,
                2,
                y,
                "Type",
                COL_TEXT_SEC,
                COL_SURF_OVERLAY,
                Attr::BOLD,
                None,
            );
            write_str(
                buf,
                10,
                y,
                "Detail",
                COL_TEXT_SEC,
                COL_SURF_OVERLAY,
                Attr::BOLD,
                None,
            );
            if panel_width > 14 {
                write_str(
                    buf,
                    panel_width - 14,
                    y,
                    "Time",
                    COL_TEXT_SEC,
                    COL_SURF_OVERLAY,
                    Attr::BOLD,
                    None,
                );
            }
        }

        let event_rows = content_height.saturating_sub(1);
        let now_ms = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|d| d.as_millis() as u64)
            .unwrap_or(0);

        for row in 0..event_rows.min(self.current_events.len()) {
            let y = content_top + 1 + row;
            let evt = &self.current_events[row];
            fill_row(buf, y, 0, panel_width, COL_TEXT_PRI, COL_SURF_RAISED);

            let type_str = match evt.kind {
                EventKind::Key => "key   ",
                EventKind::Mouse => "mouse ",
                EventKind::Paste => "paste ",
                EventKind::Resize => "resize",
            };
            let type_fg = match evt.kind {
                EventKind::Key => COL_BRAND,
                EventKind::Mouse => COL_SUCCESS,
                EventKind::Paste => COL_WARNING,
                EventKind::Resize => COL_TEXT_SEC,
            };
            write_str(
                buf,
                2,
                y,
                type_str,
                type_fg,
                COL_SURF_RAISED,
                Attr::NONE,
                None,
            );

            let max_detail = panel_width.saturating_sub(22);
            let detail = if evt.detail.len() > max_detail && max_detail > 1 {
                format!("{}\u{2026}", &evt.detail[..max_detail - 1])
            } else {
                evt.detail.clone()
            };
            write_str(
                buf,
                10,
                y,
                &detail,
                COL_TEXT_PRI,
                COL_SURF_RAISED,
                Attr::NONE,
                None,
            );

            let ago = now_ms.saturating_sub(evt.timestamp);
            let time_str = if ago < 1000 {
                format!("{}ms", ago)
            } else if ago < 60000 {
                format!("{:.1}s", ago as f64 / 1000.0)
            } else {
                format!("{}m", ago / 60000)
            };
            if panel_width > 2 + time_str.len() {
                write_str(
                    buf,
                    panel_width - 2 - time_str.len(),
                    y,
                    &time_str,
                    COL_TEXT_DIM,
                    COL_SURF_RAISED,
                    Attr::NONE,
                    None,
                );
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_overlay_creation() {
        let overlay = DevToolsOverlay::new(DevToolsOverlayOptions::default());
        assert!(!overlay.is_visible());
    }

    #[test]
    fn test_overlay_toggle() {
        let mut overlay = DevToolsOverlay::new(DevToolsOverlayOptions::default());
        overlay.toggle();
        assert!(overlay.is_visible());
        overlay.toggle();
        assert!(!overlay.is_visible());
    }

    #[test]
    fn test_overlay_panels() {
        let mut overlay = DevToolsOverlay::new(DevToolsOverlayOptions::default());
        assert_eq!(overlay.get_panel(), DevToolsPanel::Tree);
        overlay.select_next_panel();
        assert_eq!(overlay.get_panel(), DevToolsPanel::Styles);
        overlay.select_prev_panel();
        assert_eq!(overlay.get_panel(), DevToolsPanel::Tree);
    }

    #[test]
    fn test_overlay_set_metrics() {
        let mut overlay = DevToolsOverlay::new(DevToolsOverlayOptions::default());
        let metrics = PerformanceMetrics {
            frame_count: 1,
            last_paint_ms: 5.0,
            last_diff_ms: 2.0,
            last_flush_ms: 1.0,
            avg_fps: 60,
            cells_changed: 10,
            total_cells: 1920,
        };
        overlay.set_metrics(metrics);
        assert!(overlay.current_metrics.is_some());
    }

    #[test]
    fn test_overlay_update_tree() {
        let mut overlay = DevToolsOverlay::new(DevToolsOverlayOptions::default());
        let nodes = vec![InspectorNode {
            id: 1,
            tag: "Box".to_string(),
            props: std::collections::HashMap::new(),
            depth: 0,
            child_count: 2,
            width: 80,
            height: 24,
            x: 0,
            y: 0,
        }];
        overlay.update_tree(&nodes);
        assert!(!overlay.tree_entries.is_empty());
    }

    #[test]
    fn test_overlay_tree_navigation() {
        let mut overlay = DevToolsOverlay::new(DevToolsOverlayOptions::default());
        let nodes = vec![
            InspectorNode {
                id: 1,
                tag: "A".to_string(),
                props: std::collections::HashMap::new(),
                depth: 0,
                child_count: 0,
                width: 10,
                height: 1,
                x: 0,
                y: 0,
            },
            InspectorNode {
                id: 2,
                tag: "B".to_string(),
                props: std::collections::HashMap::new(),
                depth: 0,
                child_count: 0,
                width: 10,
                height: 1,
                x: 0,
                y: 0,
            },
        ];
        overlay.update_tree(&nodes);
        assert_eq!(overlay.selected_idx, 0);
        overlay.select_next();
        assert_eq!(overlay.selected_idx, 1);
        overlay.select_prev();
        assert_eq!(overlay.selected_idx, 0);
    }

    #[test]
    fn test_overlay_paint_not_visible() {
        let mut overlay = DevToolsOverlay::new(DevToolsOverlayOptions::default());
        let mut buf = ScreenBuffer::new(80, 24);
        overlay.on_paint(&mut buf);
    }
}
