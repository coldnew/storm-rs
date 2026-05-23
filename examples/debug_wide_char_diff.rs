//! Wide char diff test — bordered box with CJK, SPACE toggles border color.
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
    let mut red_border = false;
    loop {
        let bcol = if red_border { "#ff4444" } else { "#888888" };
        write!(
            out,
            "\x1b[2J\x1b[H{}{bold}Wide Char Border Bug{r}",
            fg("#ffffff"),
            bold = "\x1b[1m",
            r = RESET
        )?;
        write!(out, "\n\r{}┌────────────────────────┐", fg(bcol))?;
        write!(
            out,
            "\n\r│ {}你好世界{} {}│",
            fg("#66aaff"),
            RESET,
            fg(bcol)
        )?;
        write!(
            out,
            "\n\r│ {}测试中文{} {}│",
            fg("#ff66aa"),
            RESET,
            fg(bcol)
        )?;
        write!(
            out,
            "\n\r│ {}边界检查{} {}│",
            fg("#aaff66"),
            RESET,
            fg(bcol)
        )?;
        write!(out, "\n\r└────────────────────────┘{}", RESET)?;
        write!(
            out,
            "\n\r\n\r{}SPACE=toggle border  q=quit{}",
            fg("#888888"),
            RESET
        )?;
        out.flush()?;
        if let Event::Key(k) = crossterm::event::read()? {
            match (k.modifiers, k.code) {
                (KeyModifiers::CONTROL, KeyCode::Char('c')) | (_, KeyCode::Char('q')) => break,
                (_, KeyCode::Char(' ')) => red_border = !red_border,
                _ => {}
            }
        }
    }
    execute!(out, LeaveAlternateScreen)?;
    disable_raw_mode()
}
