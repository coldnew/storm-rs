//! Element reorder test. SPACE cycles: ABC→CAB→BCA.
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
    let items = [
        ("AAAA", "#ff4444"),
        ("BBBB", "#44ff44"),
        ("CCCC", "#4444ff"),
    ];
    let mut order: [usize; 3] = [0, 1, 2];
    loop {
        write!(
            out,
            "\x1b[2J\x1b[H{}{bold}Element Reorder Test{r}",
            fg("#ffffff"),
            bold = "\x1b[1m",
            r = RESET
        )?;
        for (i, &idx) in order.iter().enumerate() {
            let (text, color) = items[idx];
            write!(out, "\n\r{}{}{}  [position {}]", fg(color), text, RESET, i)?;
        }
        write!(out, "\n\r\n\r{}SPACE=cycle q=quit{}", fg("#888888"), RESET)?;
        out.flush()?;
        if let Event::Key(k) = crossterm::event::read()? {
            match (k.modifiers, k.code) {
                (KeyModifiers::CONTROL, KeyCode::Char('c')) | (_, KeyCode::Char('q')) => break,
                (_, KeyCode::Char(' ')) => order = [order[1], order[2], order[0]],
                _ => {}
            }
        }
    }
    execute!(out, LeaveAlternateScreen)?;
    disable_raw_mode()
}
