//! Calendar component.

/// Simple month calendar view.
pub struct Calendar {
    pub month_label: String,
    pub days: Vec<u8>,
    pub selected_day: Option<u8>,
}

impl Calendar {
    pub fn new(month_label: &str, days_in_month: u8) -> Self {
        let days: Vec<u8> = (1..=days_in_month).collect();
        Self {
            month_label: month_label.to_string(),
            days,
            selected_day: None,
        }
    }

    pub fn selected_day(mut self, day: u8) -> Self {
        if self.days.contains(&day) {
            self.selected_day = Some(day);
        }
        self
    }

    pub fn render(&self) -> String {
        let mut out = vec![self.month_label.clone(), "Mo Tu We Th Fr Sa Su".to_string()];
        let mut row = Vec::new();
        for day in &self.days {
            let d = if Some(*day) == self.selected_day {
                format!("[{day:>2}]")
            } else {
                format!(" {day:>2}")
            };
            row.push(d);
            if row.len() == 7 {
                out.push(row.join(" "));
                row.clear();
            }
        }
        if !row.is_empty() {
            out.push(row.join(" "));
        }
        out.join("\n")
    }
}

impl crate::reconciler::paint::Paint for Calendar {
    fn paint(
        &self,
        buffer: &mut crate::core::buffer::ScreenBuffer,
        x: usize,
        y: usize,
        width: usize,
        clip: &crate::reconciler::renderer::ClipRect,
    ) {
        let header_fg = crate::core::types::parse_color(Some("cyan".to_string()));
        let day_fg = crate::core::types::DEFAULT_COLOR;
        let selected_fg = crate::core::types::parse_color(Some("black".to_string()));
        let selected_bg = crate::core::types::parse_color(Some("cyan".to_string()));
        let day_name_fg = crate::core::types::parse_color(Some("gray".to_string()));

        crate::reconciler::renderer::paint_text_with_bg(
            buffer,
            x,
            y,
            width,
            &self.month_label,
            header_fg,
            crate::core::types::DEFAULT_COLOR,
            crate::core::types::Attr::BOLD,
            crate::core::types::DEFAULT_COLOR,
            clip,
        );
        crate::reconciler::renderer::paint_text_with_bg(
            buffer,
            x,
            y + 1,
            width,
            "Mo Tu We Th Fr Sa Su",
            day_name_fg,
            crate::core::types::DEFAULT_COLOR,
            crate::core::types::Attr::NONE,
            crate::core::types::DEFAULT_COLOR,
            clip,
        );

        let mut cy = y + 2;
        let mut cx = x;
        for day in &self.days {
            let is_selected = Some(*day) == self.selected_day;
            let day_str = format!("{:>2}", day);
            if is_selected {
                crate::reconciler::renderer::paint_text_with_bg(
                    buffer,
                    cx,
                    cy,
                    3,
                    &day_str,
                    selected_fg,
                    selected_bg,
                    crate::core::types::Attr::BOLD,
                    crate::core::types::DEFAULT_COLOR,
                    clip,
                );
            } else {
                crate::reconciler::renderer::paint_text_with_bg(
                    buffer,
                    cx,
                    cy,
                    3,
                    &day_str,
                    day_fg,
                    crate::core::types::DEFAULT_COLOR,
                    crate::core::types::Attr::NONE,
                    crate::core::types::DEFAULT_COLOR,
                    clip,
                );
            }
            cx += 3;
            let day_of_week = (*day as usize - 1) % 7;
            if day_of_week == 6 {
                cx = x;
                cy += 1;
            }
        }
    }

    fn natural_height(&self, _width: usize) -> usize {
        8
    }
}
