//! Resize test. Shows terminal dimensions + alternating colored rows.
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

fn bg(c: &str) -> String {
    let hex = c.replace('#', "");
    let r = u8::from_str_radix(&hex[0..2], 16).unwrap_or(0);
    let g = u8::from_str_radix(&hex[2..4], 16).unwrap_or(0);
    let b = u8::from_str_radix(&hex[4..6], 16).unwrap_or(0);
    format!("\x1b[48;2;{};{};{}m", r, g, b)
}

fn main() -> io::Result<()> {
    enable_raw_mode()?;
    let mut out = io::stdout();
    execute!(out, EnterAlternateScreen)?;
    loop {
        let (w, h) = crossterm::terminal::size()?;
        write!(
            out,
            "\x1b[2J\x1b[H{0}{bold}Resize Test{r}  {1}{2}x{3}{4}",
            fg("#ffffff"),
            fg("#ff8800"),
            w,
            h,
            RESET,
            bold = "\x1b[1m",
            r = RESET,
        )?;
        let colors = [("#222244", "#aaaacc"), ("#442222", "#ccaaaa")];
        for row in 2..h {
            let (bcol, fcol) = colors[(row as usize) % 2];
            write!(out, "\x1b[{};1H{}{}", row, bg(bcol), fg(fcol))?;
            for _ in 0..w {
                write!(out, " ")?;
            }
        }
        write!(out, "{}\x1b[{};1H{}q=quit", RESET, h, fg("#888888"))?;
        out.flush()?;
        if crossterm::event::poll(std::time::Duration::from_millis(200))? {
            if let Event::Key(k) = crossterm::event::read()? {
                match (k.modifiers, k.code) {
                    (KeyModifiers::CONTROL, KeyCode::Char('c')) | (_, KeyCode::Char('q')) => break,
                    _ => {}
                }
            }
        }
    }
    execute!(out, LeaveAlternateScreen)?;
    disable_raw_mode()
}
