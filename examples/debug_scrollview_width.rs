//! ScrollView width test. 30 lines of width-2 chars, arrows scroll.
use crossterm::{
    event::{Event, KeyCode, KeyModifiers},
    execute,
    terminal::{disable_raw_mode, enable_raw_mode, EnterAlternateScreen, LeaveAlternateScreen},
};
use std::io::{self, Write};

const RESET: &str = "\x1b[0m";

fn fg(c: &str) -> String {
    let hex = c.replace('#', "");
    let r = u8::from_str_radix(&hex[0..2], 16).unwrap_or(0);
    let g = u8::from_str_radix(&hex[2..4], 16).unwrap_or(0);
    let b = u8::from_str_radix(&hex[4..6], 16).unwrap_or(0);
    format!("\x1b[38;2;{};{};{}m", r, g, b)
}

fn main() -> io::Result<()> {
    enable_raw_mode()?;
    let mut out = io::stdout();
    execute!(out, EnterAlternateScreen)?;
    let (w, h) = crossterm::terminal::size()?;
    let total: usize = 30;
    let mut scroll: usize = 0;
    let vis = (h as usize).saturating_sub(4);
    let line_len = (w as usize).saturating_sub(2);
    loop {
        write!(
            out,
            "\x1b[2J\x1b[H{}{bold}ScrollView Width Test{r}",
            fg("#ffffff"),
            bold = "\x1b[1m",
            r = RESET
        )?;
        let end = (scroll + vis).min(total);
        for i in scroll..end {
            let ch = match i % 5 {
                0 => "#",
                1 => "=",
                2 => "+",
                3 => "-",
                _ => "~",
            };
            let color = match i % 3 {
                0 => "#66aaff",
                1 => "#ff66aa",
                _ => "#aaff66",
            };
            let line = ch.repeat(line_len);
            write!(out, "\n\r{}{}{}", fg(color), line, RESET)?;
        }
        write!(
            out,
            "\n\r{}↑↓scroll q=quit  scroll={}/{}",
            fg("#888888"),
            scroll,
            total
        )?;
        out.flush()?;
        if let Event::Key(k) = crossterm::event::read()? {
            match (k.modifiers, k.code) {
                (KeyModifiers::CONTROL, KeyCode::Char('c')) | (_, KeyCode::Char('q')) => break,
                (_, KeyCode::Up) => scroll = scroll.saturating_sub(1),
                (_, KeyCode::Down) => scroll = (scroll + 1).min(total.saturating_sub(vis)),
                _ => {}
            }
        }
    }
    execute!(out, LeaveAlternateScreen)?;
    disable_raw_mode()
}
