//! Absolute positioning test. Arrow keys move a bordered box.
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

fn pos(row: u16, col: u16) -> String {
    format!("\x1b[{};{}H", row, col)
}

fn main() -> io::Result<()> {
    enable_raw_mode()?;
    let mut out = io::stdout();
    execute!(out, EnterAlternateScreen)?;
    let (w, h) = crossterm::terminal::size()?;
    let mut bx: u16 = w / 2;
    let mut by: u16 = h / 2;
    loop {
        write!(
            out,
            "\x1b[2J\x1b[H{}{bold}Absolute Position Test{r}",
            fg("#ffffff"),
            bold = "\x1b[1m",
            r = RESET
        )?;
        write!(out, "{}{}TL{}", pos(2, 1), fg("#ff0000"), RESET)?;
        write!(out, "{}{}TR{}", pos(2, w - 3), fg("#00ff00"), RESET)?;
        write!(out, "{}{}BL{}", pos(h - 1, 1), fg("#ffff00"), RESET)?;
        write!(out, "{}{}BR{}", pos(h - 1, w - 3), fg("#0000ff"), RESET)?;
        write!(out, "{}┌────┐", pos(by, bx))?;
        write!(out, "{}│box │", pos(by + 1, bx))?;
        write!(out, "{}└────┘", pos(by + 2, bx))?;
        write!(out, "{}pos=({},{}) q=quit", pos(4, 2), bx, by)?;
        out.flush()?;
        if let Event::Key(k) = crossterm::event::read()? {
            match (k.modifiers, k.code) {
                (KeyModifiers::CONTROL, KeyCode::Char('c')) | (_, KeyCode::Char('q')) => break,
                (_, KeyCode::Left) => bx = bx.saturating_sub(1),
                (_, KeyCode::Right) => bx = bx.saturating_add(1).min(w - 6),
                (_, KeyCode::Up) => by = by.saturating_sub(1),
                (_, KeyCode::Down) => by = by.saturating_add(1).min(h - 3),
                _ => {}
            }
        }
    }
    execute!(out, LeaveAlternateScreen)?;
    disable_raw_mode()
}
