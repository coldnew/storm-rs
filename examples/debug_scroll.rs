//! Scroll clamp test. a=add5, d=remove5, arrows scroll.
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
    let (_, h) = crossterm::terminal::size()?;
    let mut n: usize = 30;
    let mut scroll: usize = 0;
    let vis = (h as usize).saturating_sub(4);
    loop {
        write!(
            out,
            "\x1b[2J\x1b[H{}{bold}Scroll Clamp Test{r}",
            fg("#ffffff"),
            bold = "\x1b[1m",
            r = RESET
        )?;
        let end = (scroll + vis).min(n);
        for i in scroll..end {
            let color = if i % 2 == 0 { "#6688aa" } else { "#aa8866" };
            write!(out, "\n\r{}  line {:04}{}", fg(color), i, RESET)?;
        }
        write!(
            out,
            "\n\r{}a=add5 d=remove5 ↑↓scroll q=quit  n={} scroll={}",
            fg("#888888"),
            n,
            scroll
        )?;
        out.flush()?;
        if let Event::Key(k) = crossterm::event::read()? {
            match (k.modifiers, k.code) {
                (KeyModifiers::CONTROL, KeyCode::Char('c')) | (_, KeyCode::Char('q')) => break,
                (_, KeyCode::Char('a')) => n += 5,
                (_, KeyCode::Char('d')) => n = n.saturating_sub(5),
                (_, KeyCode::Up) => scroll = scroll.saturating_sub(1),
                (_, KeyCode::Down) => scroll = (scroll + 1).min(n.saturating_sub(vis)),
                _ => {}
            }
        }
    }
    execute!(out, LeaveAlternateScreen)?;
    disable_raw_mode()
}
