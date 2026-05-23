//! Absolute positioning without explicit size.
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
    write!(
        out,
        "\x1b[2J\x1b[H{}{bold}Absolute Natural Size Test{r}",
        fg("#ffffff"),
        bold = "\x1b[1m",
        r = RESET
    )?;
    write!(out, "{}{}TL{}", pos(3, 1), fg("#ff6666"), RESET)?;
    write!(out, "{}{}TR{}", pos(3, w - 3), fg("#66ff66"), RESET)?;
    write!(out, "{}{}BL{}", pos(h, 1), fg("#6666ff"), RESET)?;
    write!(out, "{}{}BR{}", pos(h, w - 3), fg("#ffff66"), RESET)?;
    write!(
        out,
        "{}{}CENTER{}",
        pos(h / 2, w / 2 - 3),
        fg("#ff66ff"),
        RESET
    )?;
    write!(out, "{}q=quit", pos(5, 2))?;
    out.flush()?;
    loop {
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
