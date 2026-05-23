//! Wide character edge test — ASCII + CJK at boundary widths.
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
    loop {
        let (w, _) = crossterm::terminal::size()?;
        write!(
            out,
            "\x1b[2J\x1b[H{}{bold}Wide Char Edge Test{r}",
            fg("#ffffff"),
            bold = "\x1b[1m",
            r = RESET
        )?;
        let rows = [
            ("ABC", "你好", "#66aaff"),
            ("XY", "世界世", "#ff66aa"),
            ("M", "界界界界", "#aaff66"),
            ("12", "你好世界", "#ffaa66"),
            ("-----", "你好世", "#aa66ff"),
        ];
        for (ascii, cjk, color) in &rows {
            let mut line = String::new();
            line.push_str(ascii);
            line.push_str(cjk);
            let pad = w as usize;
            if line.chars().count() < pad {
                for _ in 0..(pad - line.chars().count()) {
                    line.push(' ');
                }
            }
            write!(
                out,
                "\n\r{}{}{}",
                fg(color),
                &line[..line.ceil_char_boundary(pad.min(line.len()))],
                RESET
            )?;
        }
        write!(out, "\n\r\n\r{}q=quit  width={}", fg("#888888"), w)?;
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
