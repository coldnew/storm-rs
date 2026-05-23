//! Storm Agent — Interactive AI agent chat interface.
//!
//! Welcome screen with rotating 3D diamond, then chat.
//! Usage: cargo run --example storm_agent

use crossterm::{
    event::{Event, KeyCode, KeyModifiers},
    execute,
    terminal::{disable_raw_mode, enable_raw_mode, EnterAlternateScreen, LeaveAlternateScreen},
};
use std::io::{self, Write};
use std::time::{Duration, Instant};

const RESET: &str = "\x1b[0m";
const BOLD: &str = "\x1b[1m";
const DIM: &str = "\x1b[2m";

fn fg(c: &str) -> String {
    let hex = c.replace('#', "");
    let r = u8::from_str_radix(&hex[0..2], 16).unwrap_or(0);
    let g = u8::from_str_radix(&hex[2..4], 16).unwrap_or(0);
    let b = u8::from_str_radix(&hex[4..6], 16).unwrap_or(0);
    format!("\x1b[38;2;{};{};{}m", r, g, b)
}

const LOGO_FRAMES: &[&[&str]] = &[
    &[
        "    ██    ",
        "  ██  ██  ",
        "██  ◆◆  ██",
        "  ██  ██  ",
        "    ██    ",
    ],
    &[
        "    █▓    ",
        "  █▓  ▓█  ",
        "█▓  ◆◆  ▓█",
        "  █▓  ▓█  ",
        "    █▓    ",
    ],
    &[
        "    ▓▒    ",
        "  ▓▒  ▒▓  ",
        "▓▒  ◆◆  ▒▓",
        "  ▓▒  ▒▓  ",
        "    ▓▒    ",
    ],
    &[
        "    ▒░    ",
        "    ▒░    ",
        "    ▒░    ",
        "    ▒░    ",
        "    ▒░    ",
    ],
    &[
        "    ▒▓    ",
        "  ▓▒  ▒▓  ",
        "▓▒  ◆◆  ▒▓",
        "  ▓▒  ▒▓  ",
        "    ▒▓    ",
    ],
    &[
        "    ▓█    ",
        "  ▓█  █▓  ",
        "▓█  ◆◆  █▓",
        "  ▓█  █▓  ",
        "    ▓█    ",
    ],
    &[
        "    █▓    ",
        "  ██  ▓█  ",
        "██  ◆◆  ▓█",
        "  ██  ▓█  ",
        "    █▓    ",
    ],
    &[
        "    ██    ",
        "  ██  █▓  ",
        "██  ◆◆  █▓",
        "  ██  █▓  ",
        "    ██    ",
    ],
];

struct Message {
    role: String,
    text: String,
}

fn main() -> io::Result<()> {
    enable_raw_mode()?;
    let mut stdout = io::stdout();
    execute!(stdout, EnterAlternateScreen)?;
    let (w, h) = crossterm::terminal::size()?;

    let start = Instant::now();
    let mut phase = 0u8; // 0=welcome, 1=chat
    let mut logo_frame = 0usize;
    let mut messages: Vec<Message> = vec![Message {
        role: "assistant".into(),
        text: "Hello! I'm Storm Agent with persistent memory. How can I help?".into(),
    }];
    let mut input_buf = String::new();
    let mut scroll_offset = 0usize;

    loop {
        let elapsed = start.elapsed().as_millis() as u64;

        if phase == 0 && elapsed > 3000 {
            phase = 1;
        }

        let mut lines: Vec<String> = Vec::new();

        match phase {
            0 => {
                logo_frame = ((elapsed / 150) % 8) as usize;
                let countdown = 3 - (elapsed / 1000) as u64;
                let pad_top = (h as usize).saturating_sub(10) / 2;
                for _ in 0..pad_top {
                    lines.push(String::new());
                }
                let frame = LOGO_FRAMES[logo_frame];
                for row in frame {
                    lines.push(format!("{}{}{}", fg("#82AAFF"), row, RESET));
                }
                lines.push(String::new());
                lines.push(format!(
                    "{}{}Storm Agent{} {}v0.8.2{}",
                    BOLD,
                    fg("#C0CAF5"),
                    RESET,
                    fg("#565F89"),
                    RESET
                ));
                lines.push(format!(
                    "{}claude-3.5-sonnet | API key auth{}",
                    fg("#565F89"),
                    RESET
                ));
                lines.push(format!(
                    "{}{}{}",
                    fg("#565F89"),
                    std::env::current_dir().unwrap_or_default().display(),
                    RESET
                ));
                if countdown > 0 {
                    lines.push(format!(
                        "{}Starting in {}...{}",
                        fg("#46484A"),
                        countdown,
                        RESET
                    ));
                }
            }
            1 => {
                lines.push(format!(
                    "{}{}◆ storm agent{} {}claude-3.5-sonnet{}",
                    BOLD,
                    fg("#82AAFF"),
                    RESET,
                    fg("#565F89"),
                    RESET
                ));
                lines.push(format!("{}{}{}", DIM, "─".repeat(w as usize), RESET));

                let visible = (h as usize).saturating_sub(5);
                let start_idx = if messages.len() > visible {
                    messages.len().saturating_sub(visible)
                } else {
                    0
                };
                for msg in &messages[start_idx..] {
                    let (prefix, color) = match msg.role.as_str() {
                        "user" => ("▸ ", "#82AAFF"),
                        "assistant" => ("◆ ", "#50C878"),
                        _ => ("  ", "#C0CAF5"),
                    };
                    lines.push(format!("{}{}{}{}", fg(color), prefix, msg.text, RESET));
                }

                let remaining = (h as usize).saturating_sub(lines.len() + 3);
                for _ in 0..remaining {
                    lines.push(String::new());
                }

                lines.push(format!("{}{}{}", DIM, "─".repeat(w as usize), RESET));
                lines.push(format!(
                    "{}▸ {}{}",
                    fg("#82AAFF"),
                    input_buf,
                    DIM.to_string() + "█" + RESET
                ));
            }
            _ => {}
        }

        write!(stdout, "\x1b[H\x1b[J")?;
        for (i, line) in lines.iter().enumerate().take(h as usize) {
            write!(stdout, "\x1b[{};1H{}", i + 1, line)?;
        }
        stdout.flush()?;

        if crossterm::event::poll(Duration::from_millis(50))? {
            if let Event::Key(key) = crossterm::event::read()? {
                match key.code {
                    KeyCode::Char('c') if key.modifiers.contains(KeyModifiers::CONTROL) => break,
                    KeyCode::Char('q') => break,
                    KeyCode::Enter if phase == 1 => {
                        if !input_buf.is_empty() {
                            messages.push(Message {
                                role: "user".into(),
                                text: input_buf.clone(),
                            });
                            let input = input_buf.clone();
                            input_buf.clear();
                            messages.push(Message {
                                role: "assistant".into(),
                                text: format!("Processing: {}", input),
                            });
                        }
                    }
                    KeyCode::Char(c) if phase == 1 => {
                        input_buf.push(c);
                    }
                    KeyCode::Backspace if phase == 1 => {
                        input_buf.pop();
                    }
                    KeyCode::Up if phase == 1 => {
                        scroll_offset = scroll_offset.saturating_sub(1);
                    }
                    KeyCode::Down if phase == 1 => {
                        scroll_offset += 1;
                    }
                    _ => {}
                }
            }
        }
    }

    execute!(stdout, LeaveAlternateScreen)?;
    disable_raw_mode()?;
    Ok(())
}
