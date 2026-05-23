//! Overlay test. SPACE toggles a centered modal.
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
    let mut show_modal = false;
    loop {
        let (w, h) = crossterm::terminal::size()?;
        write!(
            out,
            "\x1b[2J\x1b[H{}{bold}Overlay Test{r}",
            fg("#ffffff"),
            bold = "\x1b[1m",
            r = RESET
        )?;
        for row in 3..h {
            write!(out, "{}{}", pos(row, 1), fg("#333333"))?;
            for _ in 1..w {
                write!(out, ".")?;
            }
            write!(out, "{}", RESET)?;
        }
        if show_modal {
            let mr = h / 2 - 2;
            let mc = w / 2 - 8;
            write!(out, "{}{}┌──────────────────┐", pos(mr, mc), fg("#ffffff"))?;
            write!(out, "{}│  MODAL OVERLAY   │", pos(mr + 1, mc))?;
            write!(out, "{}│  SPACE to close  │", pos(mr + 2, mc))?;
            write!(out, "{}└──────────────────┘{}", pos(mr + 3, mc), RESET)?;
        }
        write!(
            out,
            "{}{}SPACE=toggle q=quit{}",
            pos(h, 1),
            fg("#888888"),
            RESET
        )?;
        out.flush()?;
        if let Event::Key(k) = crossterm::event::read()? {
            match (k.modifiers, k.code) {
                (KeyModifiers::CONTROL, KeyCode::Char('c')) | (_, KeyCode::Char('q')) => break,
                (_, KeyCode::Char(' ')) => show_modal = !show_modal,
                _ => {}
            }
        }
    }
    execute!(out, LeaveAlternateScreen)?;
    disable_raw_mode()
}
