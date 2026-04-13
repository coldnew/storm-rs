//! Table component - data table with headers and rows.

use crate::core::buffer::ScreenBuffer;
use crate::core::types::{parse_color, Attr, DEFAULT_COLOR};
use crate::reconciler::paint::Paint;
use crate::reconciler::renderer::{paint_hline, paint_text_with_bg, ClipRect};

/// Table column definition.
#[derive(Debug, Clone)]
pub struct TableColumn {
    pub header: String,
    pub width: Option<usize>,
    pub align: ColumnAlign,
}

/// Column alignment.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ColumnAlign {
    Left,
    Center,
    Right,
}

/// Table component.
pub struct Table {
    pub columns: Vec<TableColumn>,
    pub rows: Vec<Vec<String>>,
    pub show_header: bool,
    pub show_borders: bool,
    pub stripe_rows: bool,
    pub selected_row: Option<usize>,
}

impl Table {
    pub fn new(columns: Vec<TableColumn>) -> Self {
        Self {
            columns,
            rows: Vec::new(),
            show_header: true,
            show_borders: true,
            stripe_rows: false,
            selected_row: None,
        }
    }

    pub fn with_row(mut self, row: Vec<String>) -> Self {
        self.rows.push(row);
        self
    }

    pub fn with_rows(mut self, rows: Vec<Vec<String>>) -> Self {
        self.rows = rows;
        self
    }

    pub fn with_header(mut self, show: bool) -> Self {
        self.show_header = show;
        self
    }

    pub fn with_borders(mut self, show: bool) -> Self {
        self.show_borders = show;
        self
    }

    pub fn with_stripes(mut self, show: bool) -> Self {
        self.stripe_rows = show;
        self
    }

    pub fn with_selected(mut self, row: usize) -> Self {
        self.selected_row = Some(row);
        self
    }

    pub fn row_count(&self) -> usize {
        self.rows.len()
    }

    pub fn column_count(&self) -> usize {
        self.columns.len()
    }

    pub fn render(&self) -> String {
        let mut output = String::new();

        if self.show_header {
            output.push_str(&self.render_header());
            output.push('\n');
            if self.show_borders {
                output.push_str(&self.render_separator());
                output.push('\n');
            }
        }

        for (i, row) in self.rows.iter().enumerate() {
            let is_selected = self.selected_row == Some(i);
            let is_stripe = self.stripe_rows && i % 2 == 1;
            let cells: Vec<String> = row
                .iter()
                .enumerate()
                .map(|(ci, cell)| {
                    let width = self.columns.get(ci).and_then(|c| c.width).unwrap_or(15);
                    let align = self
                        .columns
                        .get(ci)
                        .map(|c| c.align)
                        .unwrap_or(ColumnAlign::Left);
                    pad_align(cell, width, align)
                })
                .collect();

            let row_str = if self.show_borders {
                format!("│ {} │", cells.join(" │ "))
            } else {
                cells.join("  ")
            };

            if is_selected {
                output.push_str(&format!("\x1b[7m{}\x1b[0m", row_str));
            } else if is_stripe {
                output.push_str(&format!("\x1b[2m{}\x1b[0m", row_str));
            } else {
                output.push_str(&row_str);
            }
            output.push('\n');
        }

        output
    }

    fn render_header(&self) -> String {
        let cells: Vec<String> = self
            .columns
            .iter()
            .map(|col| {
                let width = col.width.unwrap_or(15);
                match col.align {
                    ColumnAlign::Left => format!("{:<width$}", col.header, width = width),
                    ColumnAlign::Center => format!("{:^width$}", col.header, width = width),
                    ColumnAlign::Right => format!("{:>width$}", col.header, width = width),
                }
            })
            .collect();

        if self.show_borders {
            format!("│ {} │", cells.join(" │ "))
        } else {
            cells.join("  ")
        }
    }

    fn render_separator(&self) -> String {
        let widths: Vec<String> = self
            .columns
            .iter()
            .map(|col| "─".repeat(col.width.unwrap_or(15)))
            .collect();

        format!("┼{}┼", widths.join("┼"))
    }
}

impl Paint for Table {
    fn paint(&self, buffer: &mut ScreenBuffer, x: usize, y: usize, width: usize, clip: &ClipRect) {
        let header_fg = parse_color(Some("cyan".to_string()));
        let border_fg = parse_color(Some("gray".to_string()));
        let mut cy = y;

        if self.show_header {
            let mut cx = x;
            for (i, col) in self.columns.iter().enumerate() {
                let col_w = col.width.unwrap_or(15);
                if self.show_borders && cx > x {
                    paint_text_with_bg(
                        buffer,
                        cx,
                        cy,
                        1,
                        "│",
                        border_fg,
                        DEFAULT_COLOR,
                        Attr::NONE,
                        DEFAULT_COLOR,
                        clip,
                    );
                    cx += 1;
                }
                let header_text = pad_align(&col.header, col_w, col.align);
                paint_text_with_bg(
                    buffer,
                    cx,
                    cy,
                    col_w,
                    &header_text,
                    header_fg,
                    DEFAULT_COLOR,
                    Attr::BOLD,
                    DEFAULT_COLOR,
                    clip,
                );
                cx += col_w;
            }
            cy += 1;

            if self.show_borders {
                let col_w: usize = self.columns.iter().map(|c| c.width.unwrap_or(15)).sum();
                paint_hline(
                    buffer,
                    cy,
                    x,
                    x + col_w + self.columns.len().saturating_sub(1),
                    '─',
                    border_fg,
                    DEFAULT_COLOR,
                    clip,
                );
                cy += 1;
            }
        }

        for (ri, row) in self.rows.iter().enumerate() {
            if cy >= clip.y2 {
                break;
            }
            let is_selected = self.selected_row == Some(ri);
            let row_fg = if is_selected {
                parse_color(Some("black".to_string()))
            } else {
                DEFAULT_COLOR
            };
            let row_bg = if is_selected {
                parse_color(Some("cyan".to_string()))
            } else {
                DEFAULT_COLOR
            };
            let is_stripe = self.stripe_rows && ri % 2 == 1;
            let stripe_bg = if is_stripe && !is_selected {
                parse_color(Some("236".to_string()))
            } else {
                row_bg
            };

            let mut cx = x;
            for (ci, cell) in row.iter().enumerate() {
                let col_w = self.columns.get(ci).and_then(|c| c.width).unwrap_or(15);
                let align = self
                    .columns
                    .get(ci)
                    .map(|c| c.align)
                    .unwrap_or(ColumnAlign::Left);
                if self.show_borders && cx > x {
                    paint_text_with_bg(
                        buffer,
                        cx,
                        cy,
                        1,
                        "│",
                        border_fg,
                        stripe_bg,
                        Attr::NONE,
                        DEFAULT_COLOR,
                        clip,
                    );
                    cx += 1;
                }
                let cell_text = pad_align(cell, col_w, align);
                paint_text_with_bg(
                    buffer,
                    cx,
                    cy,
                    col_w,
                    &cell_text,
                    row_fg,
                    stripe_bg,
                    Attr::NONE,
                    DEFAULT_COLOR,
                    clip,
                );
                cx += col_w;
            }
            cy += 1;
        }
    }

    fn natural_height(&self, width: usize) -> usize {
        let mut h = self.rows.len();
        if self.show_header {
            h += 1;
            if self.show_borders {
                h += 1;
            }
        }
        h.max(1)
    }
}

fn pad_align(text: &str, width: usize, align: ColumnAlign) -> String {
    let len = text.chars().count();
    if len >= width {
        let mut s = text.chars().take(width).collect::<String>();
        if len > width && width > 0 {
            s.replace_range(width - 1.., "…");
        }
        return s;
    }
    let pad = width - len;
    match align {
        ColumnAlign::Left => format!("{}{}", text, " ".repeat(pad)),
        ColumnAlign::Right => format!("{}{}", " ".repeat(pad), text),
        ColumnAlign::Center => {
            let left = pad / 2;
            let right = pad - left;
            format!("{}{}{}", " ".repeat(left), text, " ".repeat(right))
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_table_basic() {
        let table = Table::new(vec![
            TableColumn {
                header: "Name".to_string(),
                width: Some(10),
                align: ColumnAlign::Left,
            },
            TableColumn {
                header: "Age".to_string(),
                width: Some(5),
                align: ColumnAlign::Right,
            },
        ])
        .with_row(vec!["Alice".to_string(), "30".to_string()])
        .with_row(vec!["Bob".to_string(), "25".to_string()]);

        assert_eq!(table.row_count(), 2);
        assert_eq!(table.column_count(), 2);

        let rendered = table.render();
        assert!(rendered.contains("Name"));
        assert!(rendered.contains("Alice"));
        assert!(rendered.contains("Bob"));
    }

    #[test]
    fn test_table_no_header() {
        let table = Table::new(vec![TableColumn {
            header: "X".to_string(),
            width: Some(5),
            align: ColumnAlign::Left,
        }])
        .with_header(false)
        .with_row(vec!["data".to_string()]);

        let rendered = table.render();
        assert!(!rendered.contains("X"));
        assert!(rendered.contains("data"));
    }
}
