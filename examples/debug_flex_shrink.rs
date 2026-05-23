//! flexShrink test — prefix stays 2 chars, fill expands.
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
    let (w, _) = crossterm::terminal::size()?;
    let widths: Vec<u16> = [10, 20, 30, 40, w].to_vec();
    loop {
        write!(
            out,
            "\x1b[2J\x1b[H{}{bold}flexShrink Prefix Test{r}",
            fg("#ffffff"),
            bold = "\x1b[1m",
            r = RESET
        )?;
        for (i, &width) in widths.iter().enumerate() {
            let fill = width.saturating_sub(2) as usize;
            write!(
                out,
                "\n\r{}AB{}{}{}",
                fg("#ff8800"),
                fg("#444444"),
                "X".repeat(fill),
                RESET
            )?;
            write!(out, "  ← width={}", width)?;
            let _ = i;
        }
        write!(out, "\n\r\n\r{}q=quit{}", fg("#888888"), RESET)?;
        out.flush()?;
        if let Event::Key(k) = crossterm::event::read()? {
            match (k.modifiers, k.code) {
                (KeyModifiers::CONTROL, KeyCode::Char('c')) | (_, KeyCode::Char('q')) => break,
                _ => {}
            }
        }
    }
    execute!(out, LeaveAlternateScreen)?;
    disable_raw_mode()
}
