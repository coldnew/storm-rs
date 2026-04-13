//! DataGrid component.

use super::table::{Table, TableColumn};

/// DataGrid component backed by table rendering.
pub struct DataGrid {
    pub columns: Vec<TableColumn>,
    pub rows: Vec<Vec<String>>,
    pub selected_row: Option<usize>,
    pub show_header: bool,
    pub show_borders: bool,
    pub stripe_rows: bool,
    pub sort_by: Option<usize>,
    pub descending: bool,
    pub filter_query: Option<String>,
}

impl DataGrid {
    pub fn new(columns: Vec<TableColumn>) -> Self {
        Self {
            columns,
            rows: Vec::new(),
            selected_row: None,
            show_header: true,
            show_borders: true,
            stripe_rows: false,
            sort_by: None,
            descending: false,
            filter_query: None,
        }
    }

    pub fn with_rows(mut self, rows: Vec<Vec<String>>) -> Self {
        self.rows = rows;
        self
    }

    pub fn with_selected(mut self, index: usize) -> Self {
        self.selected_row = Some(index);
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

    pub fn with_sort(mut self, column: usize, descending: bool) -> Self {
        self.sort_by = Some(column);
        self.descending = descending;
        self
    }

    pub fn with_filter(mut self, query: &str) -> Self {
        self.filter_query = Some(query.to_lowercase());
        self
    }

    fn processed_rows(&self) -> Vec<Vec<String>> {
        let mut rows = self.rows.clone();

        if let Some(query) = &self.filter_query {
            rows.retain(|row| row.iter().any(|c| c.to_lowercase().contains(query)));
        }

        if let Some(col) = self.sort_by {
            rows.sort_by(|a, b| {
                let av = a.get(col).map(|s| s.as_str()).unwrap_or("");
                let bv = b.get(col).map(|s| s.as_str()).unwrap_or("");
                av.cmp(bv)
            });
            if self.descending {
                rows.reverse();
            }
        }

        rows
    }

    pub fn render(&self) -> String {
        let rows = self.processed_rows();
        let mut table = Table::new(self.columns.clone())
            .with_rows(rows)
            .with_header(self.show_header)
            .with_borders(self.show_borders)
            .with_stripes(self.stripe_rows);
        if let Some(i) = self.selected_row {
            table = table.with_selected(i);
        }
        table.render()
    }
}

impl crate::reconciler::paint::Paint for DataGrid {
    fn paint(
        &self,
        buffer: &mut crate::core::buffer::ScreenBuffer,
        x: usize,
        y: usize,
        width: usize,
        clip: &crate::reconciler::renderer::ClipRect,
    ) {
        let rows = self.processed_rows();
        let mut table = super::table::Table::new(self.columns.clone())
            .with_rows(rows)
            .with_header(self.show_header)
            .with_borders(self.show_borders)
            .with_stripes(self.stripe_rows);
        if let Some(i) = self.selected_row {
            table = table.with_selected(i);
        }
        table.paint(buffer, x, y, width, clip);

        if let Some(ref query) = self.filter_query {
            let filter_text = format!("Filter: {}", query);
            let table_h = table.natural_height(width);
            crate::reconciler::renderer::paint_text_with_bg(
                buffer,
                x,
                y + table_h,
                width,
                &filter_text,
                crate::core::types::parse_color(Some("yellow".to_string())),
                crate::core::types::DEFAULT_COLOR,
                crate::core::types::Attr::DIM,
                crate::core::types::DEFAULT_COLOR,
                clip,
            );
        }
    }

    fn natural_height(&self, width: usize) -> usize {
        let rows = self.processed_rows();
        let table = super::table::Table::new(self.columns.clone())
            .with_rows(rows)
            .with_header(self.show_header)
            .with_borders(self.show_borders)
            .with_stripes(self.stripe_rows);
        let mut h = table.natural_height(width);
        if self.filter_query.is_some() {
            h += 1;
        }
        h.max(1)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::components::table::ColumnAlign;

    fn columns() -> Vec<TableColumn> {
        vec![
            TableColumn {
                header: "Name".to_string(),
                width: Some(8),
                align: ColumnAlign::Left,
            },
            TableColumn {
                header: "Role".to_string(),
                width: Some(8),
                align: ColumnAlign::Left,
            },
        ]
    }

    #[test]
    fn test_data_grid_filter_sort() {
        let grid = DataGrid::new(columns())
            .with_rows(vec![
                vec!["Bob".to_string(), "Ops".to_string()],
                vec!["Alice".to_string(), "Dev".to_string()],
            ])
            .with_filter("a")
            .with_sort(0, false);
        let out = grid.render();
        assert!(out.contains("Alice"));
        assert!(!out.contains("Bob"));
    }
}
