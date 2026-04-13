//! Table rendering utilities: column sizing, separators, virtualization.

/// Default number of data rows to sample when auto-sizing columns.
pub const COL_WIDTH_SAMPLE_SIZE: usize = 100;

/// Column definition for auto-sizing.
#[derive(Debug, Clone)]
pub struct ColumnWidthInput {
    pub key: String,
    pub header: String,
    pub width: Option<usize>,
}

/// Compute column widths by sampling data rows.
pub fn compute_column_widths(
    columns: &[ColumnWidthInput],
    data: &[std::collections::HashMap<String, String>],
    extra_padding: usize,
) -> Vec<usize> {
    let sample_count = data.len().min(COL_WIDTH_SAMPLE_SIZE);
    columns
        .iter()
        .map(|col| {
            if let Some(w) = col.width {
                return w;
            }
            let mut max = col.header.len() + extra_padding;
            for row in data.iter().take(sample_count) {
                if let Some(val) = row.get(&col.key) {
                    let len = val.len();
                    if len > max {
                        max = len;
                    }
                }
            }
            max
        })
        .collect()
}

/// Build a horizontal separator line for a table.
pub fn build_separator_text(col_widths: &[usize], joiner: &str) -> String {
    col_widths
        .iter()
        .map(|w| "\u{2500}".repeat(w + 2))
        .collect::<Vec<_>>()
        .join(joiner)
}

/// Determine if a row should receive zebra-stripe background.
pub fn should_stripe(row_index: usize, stripe_enabled: bool, is_highlighted: bool) -> bool {
    stripe_enabled && row_index % 2 == 1 && !is_highlighted
}

/// Virtual window for rendering only visible rows.
#[derive(Debug, Clone)]
pub struct VirtualWindow {
    pub start: usize,
    pub end: usize,
    pub total: usize,
    pub needs_virtualization: bool,
}

/// Compute the visible row window for virtualized rendering.
pub fn compute_virtual_window(
    total_rows: usize,
    max_visible_rows: usize,
    scroll_offset: usize,
) -> VirtualWindow {
    let needs_virtualization = total_rows > max_visible_rows;
    let clamped_offset = if needs_virtualization {
        scroll_offset.min(total_rows - max_visible_rows)
    } else {
        0
    };
    let start = clamped_offset;
    let end = if needs_virtualization {
        (clamped_offset + max_visible_rows).min(total_rows)
    } else {
        total_rows
    };
    VirtualWindow {
        start,
        end,
        total: total_rows,
        needs_virtualization,
    }
}

/// Format a "Showing X-Y of Z" indicator.
pub fn format_row_indicator(start: usize, end: usize, total: usize, prefix: &str) -> String {
    format!("{}{}-{} of {}", prefix, start + 1, end, total)
}

/// Append a sort direction arrow to a header label.
pub fn header_text_with_sort(
    label: &str,
    column_key: &str,
    sort_column: Option<&str>,
    sort_direction: Option<&str>,
) -> String {
    if sort_column == Some(column_key) {
        if let Some(dir) = sort_direction {
            if dir == "asc" {
                return format!("{} \u{25B2}", label);
            } else if dir == "desc" {
                return format!("{} \u{25BC}", label);
            }
        }
    }
    label.to_string()
}

/// Pad a cell value to fit a column width with alignment.
pub fn pad_cell(text: &str, width: usize, align: &str) -> String {
    let text_len = text.chars().count();
    if text_len >= width {
        return text.chars().take(width).collect();
    }
    let padding = width - text_len;
    match align {
        "right" => format!("{}{}", " ".repeat(padding), text),
        "center" => {
            let left = padding / 2;
            let right = padding - left;
            format!("{}{}{}", " ".repeat(left), text, " ".repeat(right))
        }
        _ => format!("{}{}", text, " ".repeat(padding)),
    }
}

/// Build a single row line: each cell is ` <padded> ` joined by separator.
pub fn build_row_line(
    columns: &[(&str, Option<&str>)],
    row: &std::collections::HashMap<String, String>,
    col_widths: &[usize],
    separator: &str,
) -> String {
    columns
        .iter()
        .enumerate()
        .map(|(ci, (key, align))| {
            let text = row.get(*key).map(|s| s.as_str()).unwrap_or("");
            let align_str = align.unwrap_or("left");
            let padded = pad_cell(text, col_widths[ci], align_str);
            format!(" {} ", padded)
        })
        .collect::<Vec<_>>()
        .join(separator)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_build_separator() {
        let result = build_separator_text(&[3, 5], "\u{253C}");
        assert!(result.contains('\u{2500}'));
    }

    #[test]
    fn test_should_stripe() {
        assert!(should_stripe(1, true, false));
        assert!(!should_stripe(0, true, false));
        assert!(!should_stripe(1, true, true));
        assert!(!should_stripe(1, false, false));
    }

    #[test]
    fn test_virtual_window() {
        let vw = compute_virtual_window(100, 10, 50);
        assert!(vw.needs_virtualization);
        assert_eq!(vw.start, 50);
        assert_eq!(vw.end, 60);
    }

    #[test]
    fn test_virtual_window_small() {
        let vw = compute_virtual_window(5, 10, 0);
        assert!(!vw.needs_virtualization);
        assert_eq!(vw.start, 0);
        assert_eq!(vw.end, 5);
    }

    #[test]
    fn test_format_row_indicator() {
        assert_eq!(
            format_row_indicator(0, 10, 100, "Showing "),
            "Showing 1-10 of 100"
        );
    }

    #[test]
    fn test_header_text_with_sort() {
        assert_eq!(
            header_text_with_sort("Name", "name", Some("name"), Some("asc")),
            "Name \u{25B2}"
        );
        assert_eq!(header_text_with_sort("Name", "name", None, None), "Name");
    }

    #[test]
    fn test_pad_cell() {
        assert_eq!(pad_cell("hi", 5, "left"), "hi   ");
        assert_eq!(pad_cell("hi", 5, "right"), "   hi");
        assert_eq!(pad_cell("hi", 5, "center"), " hi  ");
    }
}
