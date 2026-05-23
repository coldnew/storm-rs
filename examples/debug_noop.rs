//! No-op rerender test. SPACE increments counter; green text stays unchanged.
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
    let mut count: u32 = 0;
    loop {
        write!(
            out,
            "\x1b[2J\x1b[H{}{bold}No-op Commit Test{r}",
            fg("#ffffff"),
            bold = "\x1b[1m",
            r = RESET
        )?;
        write!(out, "\n\r{}counter: {}{}", fg("#ff8800"), count, RESET)?;
        write!(
            out,
            "\n\r{}This text should NEVER change{}",
            fg("#00ff00"),
            RESET
        )?;
        write!(
            out,
            "\n\r\n\r{}SPACE=increment  q=quit{}",
            fg("#888888"),
            RESET
        )?;
        out.flush()?;
        if let Event::Key(k) = crossterm::event::read()? {
            match (k.modifiers, k.code) {
                (KeyModifiers::CONTROL, KeyCode::Char('c')) | (_, KeyCode::Char('q')) => break,
                (_, KeyCode::Char(' ')) => count += 1,
                _ => {}
            }
        }
    }
    execute!(out, LeaveAlternateScreen)?;
    disable_raw_mode()
}
