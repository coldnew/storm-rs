//! Capture ANSI output test.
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
    write!(
        out,
        "\x1b[2J\x1b[H{}{bold}Capture Test{r}",
        fg("#ffffff"),
        bold = "\x1b[1m",
        r = RESET
    )?;
    write!(out, "\n\r{}Line one: Hello{}", fg("#00ff00"), RESET)?;
    write!(out, "\n\r{}Line two: World{}", fg("#ff8800"), RESET)?;
    write!(out, "\n\r{}Line three: Capture{}", fg("#0088ff"), RESET)?;
    write!(out, "\n\r{}Line four: Output{}", fg("#ff00ff"), RESET)?;
    write!(
        out,
        "\n\r\n\r{}dimensions: {}x{}{}",
        fg("#888888"),
        w,
        h,
        RESET
    )?;
    write!(out, "\n\r{}q=quit{}", fg("#888888"), RESET)?;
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
