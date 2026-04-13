//! Storm Website — Interactive cinematic terminal demo
//!
//! Phase 1: Hero (0-4s) — STORM title, tagline, stats
//! Phase 2: Renderer (4-10s) — animated cell grid + diff pipeline + grid bg
//! Phase 3: Dashboard (10-16s) — dense live metrics, two-column layout + dot bg
//! Phase 4: Agent (16-21s) — AI fixing a bug + dot bg
//! Phase 5: End (21-24s) — closing logo
//!
//! Usage: cargo run --example storm_website

use crossterm::{
    event::{Event, KeyCode, KeyModifiers},
    execute,
    terminal::{disable_raw_mode, enable_raw_mode, EnterAlternateScreen, LeaveAlternateScreen},
};
use std::io::{self, Write};
use std::time::{Duration, Instant};

const C_BLUE: &str = "#82AAFF";
const C_CYAN: &str = "#50C8FF";
const C_GREEN: &str = "#50C878";
const C_AMBER: &str = "#FFCC00";
const C_ORANGE: &str = "#FF8800";
const C_RED: &str = "#FF4444";
const C_TEXT: &str = "#C0CAF5";
const C_DIM: &str = "#565F89";
const C_WHITE: &str = "#E5E2E1";
const C_GRID: &str = "#2A2F3A";

const DIAMOND: [&str; 5] = [
    "    ██    ",
    "  ██  ██  ",
    "██  ◆◆  ██",
    "  ██  ██  ",
    "    ██    ",
];

const LOGO: [&str; 6] = [
    "███████╗████████╗ ██████╗ ██████╗ ███╗   ███╗",
    "██╔════╝╚══██╔══╝██╔═══██╗██╔══██╗████╗ ████║",
    "███████╗   ██║   ██║   ██║██████╔╝██╔████╔██║",
    "╚════██║   ██║   ██║   ██║██╔══██╗██║╚██╔╝██║",
    "███████║   ██║   ╚██████╔╝██║  ██║██║ ╚═╝ ██║",
    "╚══════╝   ╚═╝    ╚═════╝ ╚═╝  ╚═╝╚═╝     ╚═╝",
];

fn fg(r: u8, g: u8, b: u8) -> String {
    format!("\x1b[38;2;{};{};{}m", r, g, b)
}

fn fgc(name: &str) -> String {
    match name {
        n if n.starts_with('#') && n.len() == 7 => {
            if let (Ok(r), Ok(g), Ok(b)) = (
                u8::from_str_radix(&n[1..3], 16),
                u8::from_str_radix(&n[3..5], 16),
                u8::from_str_radix(&n[5..7], 16),
            ) {
                fg(r, g, b)
            } else {
                String::new()
            }
        }
        _ => String::new(),
    }
}

const RESET: &str = "\x1b[0m";
const BOLD: &str = "\x1b[1m";
const DIM: &str = "\x1b[2m";
const HIDE_CURSOR: &str = "\x1b[?25l";
const SHOW_CURSOR: &str = "\x1b[?25h";

fn cursor_pos(row: usize, col: usize) -> String {
    format!("\x1b[{};{}H", row, col)
}

fn strip_ansi(s: &str) -> String {
    let mut result = String::with_capacity(s.len());
    let mut in_esc = false;
    for ch in s.chars() {
        if ch == '\x1b' {
            in_esc = true;
        } else if in_esc {
            if ch.is_ascii_alphabetic() {
                in_esc = false;
            }
        } else {
            result.push(ch);
        }
    }
    result
}

fn vis_width(s: &str) -> usize {
    strip_ansi(s).chars().count()
}

fn center(text: &str, width: usize) -> String {
    let vis = vis_width(text);
    let pad = width.saturating_sub(vis) / 2;
    format!("{}{}", " ".repeat(pad), text)
}

fn footer(accent: &str, width: usize) -> String {
    let left = format!("{}{}█◆◆█ storm{}", BOLD, fgc(accent), RESET);
    let right = format!("{}q to exit{}", fgc(C_DIM), RESET);
    let lv = vis_width(&left);
    let rv = vis_width(&right);
    let gap = width.saturating_sub(lv + rv + 4);
    format!("  {}{}{}", left, " ".repeat(gap), right)
}

fn header(title: &str, accent: &str, right: &str, width: usize) -> String {
    let left = format!("{}{}{}{}", BOLD, fgc(accent), title, RESET);
    let right_s = if right.is_empty() {
        String::new()
    } else {
        format!("{}{}{}", fgc(C_DIM), right, RESET)
    };
    let lv = vis_width(&left);
    let rv = vis_width(&right_s);
    let gap = width.saturating_sub(lv + rv + 4);
    format!("  {}{}{}", left, " ".repeat(gap), right_s)
}

fn hline(accent: &str, width: usize) -> String {
    format!(
        "  {}{}{}",
        fgc(accent),
        "─".repeat(width.saturating_sub(4)),
        RESET
    )
}

fn sparkline_str(data: &[f64], width: usize) -> String {
    let chars = ['▁', '▂', '▃', '▄', '▅', '▆', '▇', '█'];
    let min = data.iter().cloned().fold(f64::INFINITY, f64::min);
    let max = data.iter().cloned().fold(f64::NEG_INFINITY, f64::max);
    let range = if max - min == 0.0 { 1.0 } else { max - min };
    data.iter()
        .take(width)
        .map(|v| {
            let t = ((v - min) / range * 7.0).round() as usize;
            chars[t.min(7)]
        })
        .collect::<String>()
}

fn cpu_color(v: usize) -> &'static str {
    if v > 60 {
        C_RED
    } else if v > 40 {
        C_AMBER
    } else {
        C_GREEN
    }
}

fn mem_color(v: usize) -> &'static str {
    if v > 75 {
        C_AMBER
    } else {
        C_GREEN
    }
}

enum BgPattern {
    None,
    Grid { spacing: usize },
    Dots { spacing: usize },
}

struct Frame {
    lines: Vec<String>,
    bg: BgPattern,
}

impl Frame {
    fn new(bg: BgPattern) -> Self {
        Frame {
            lines: Vec::new(),
            bg,
        }
    }

    fn push(&mut self, line: String) {
        self.lines.push(line);
    }

    fn push_empty(&mut self) {
        self.lines.push(String::new());
    }

    fn render(self, width: usize, height: usize) -> String {
        let mut out = String::new();
        let num_rows = self.lines.len().max(height);

        for row in 0..num_rows {
            out.push_str(&cursor_pos(row + 1, 1));
            let line = self.lines.get(row).cloned().unwrap_or_default();
            let vis = vis_width(&line);

            if vis > 0 {
                out.push_str(&line);
            }

            if vis < width {
                match &self.bg {
                    BgPattern::Grid { spacing } => {
                        let grid_color = fgc(C_GRID);
                        for col in vis..width {
                            if col % spacing == 0 && row % spacing == 0 {
                                out.push_str(&grid_color);
                                out.push('┼');
                                out.push_str(RESET);
                            } else if row % spacing == 0 {
                                out.push_str(&grid_color);
                                out.push('─');
                                out.push_str(RESET);
                            } else if col % spacing == 0 {
                                out.push_str(&grid_color);
                                out.push('│');
                                out.push_str(RESET);
                            } else {
                                out.push(' ');
                            }
                        }
                    }
                    BgPattern::Dots { spacing } => {
                        let dot_color = fgc(C_GRID);
                        for col in vis..width {
                            if col % spacing == 0 && row % spacing == 0 {
                                out.push_str(&dot_color);
                                out.push('·');
                                out.push_str(RESET);
                            } else {
                                out.push(' ');
                            }
                        }
                    }
                    BgPattern::None => {}
                }
            }

            out.push_str(RESET);
        }

        out
    }
}

// ── Phase 1: Hero ──────────────────────────────────────────────
fn phase_hero(width: usize, height: usize, elapsed: f64) -> Frame {
    let tagline_a = ((elapsed - 1.0) / 0.8).min(1.0).max(0.0);
    let sub_a = ((elapsed - 1.5) / 0.8).min(1.0).max(0.0);
    let stats_a = ((elapsed - 2.0) / 0.8).min(1.0).max(0.0);

    let mut f = Frame::new(BgPattern::None);
    let top = height.saturating_sub(22) / 2;
    for _ in 0..top {
        f.push_empty();
    }

    for l in &DIAMOND {
        f.push(center(&format!("{}{}{}", fgc(C_BLUE), BOLD, l), width));
    }
    f.push_empty();
    for l in &LOGO {
        f.push(center(&format!("{}{}{}", fgc(C_BLUE), BOLD, l), width));
    }
    f.push_empty();
    f.push_empty();

    if tagline_a > 0.0 {
        f.push(center(
            &format!(
                "{}{}Fast. Layered. Unstoppable.{}",
                BOLD,
                fgc(C_WHITE),
                RESET
            ),
            width,
        ));
    }
    f.push_empty();
    if sub_a > 0.0 {
        f.push(center(
            &format!(
                "{}The high-performance rendering engine for terminal UIs{}",
                fgc(C_DIM),
                RESET
            ),
            width,
        ));
    }
    f.push_empty();
    f.push_empty();
    if stats_a > 0.0 {
        let stats = format!(
            "{}97 components{} {}·{} {}15 AI widgets{} {}·{} {}83 hooks{} {}·{} {}12 themes{}",
            fgc(C_BLUE),
            RESET,
            fgc(C_DIM),
            RESET,
            fgc(C_CYAN),
            RESET,
            fgc(C_DIM),
            RESET,
            fgc(C_GREEN),
            RESET,
            fgc(C_DIM),
            RESET,
            fgc(C_AMBER),
            RESET,
        );
        f.push(center(&stats, width));
    }

    for _ in 0..top {
        f.push_empty();
    }
    f.push(footer(C_BLUE, width));
    f
}

// ── Phase 2: Renderer ──────────────────────────────────────────
fn phase_renderer(width: usize, height: usize, elapsed: f64) -> Frame {
    let pipe = (elapsed / 1.0) as usize;
    let skip = 97;
    let frame_ms = 0.3 + (elapsed * 0.1).sin() * 0.2;
    let comp = 92 + (elapsed * 3.0).sin() as usize;

    let grid_w = 40.min(width.saturating_sub(20));
    let grid_h = 4;
    let mut mut_cells = std::collections::HashSet::new();
    let mut_count = 2 + ((elapsed / 0.3).sin() * 2.0).abs() as usize;
    for i in 0..mut_count.max(1) {
        let mx = (((elapsed / 0.5 + i as f64 * 1.7).sin() + 1.0) / 2.0 * grid_w as f64) as usize;
        let my = (((elapsed / 0.7 + i as f64 * 2.3).cos() + 1.0) / 2.0 * grid_h as f64) as usize;
        mut_cells.insert((mx.min(grid_w - 1), my.min(grid_h - 1)));
    }

    let mut f = Frame::new(BgPattern::Grid { spacing: 8 });
    let top = height.saturating_sub(20) / 2;
    for _ in 0..top {
        f.push_empty();
    }

    f.push(header(
        "CELL-LEVEL RENDERING",
        C_ORANGE,
        &format!("{}% cells skipped", skip),
        width,
    ));
    f.push(hline(C_ORANGE, width));
    f.push_empty();

    f.push(center(
        &format!(
            "{}{}10,000 cells per frame. Only mutations are written.{}",
            BOLD,
            fgc(C_DIM),
            RESET
        ),
        width,
    ));
    f.push_empty();

    for y in 0..grid_h {
        let row: String = (0..grid_w)
            .map(|x| {
                if mut_cells.contains(&(x, y)) {
                    format!("{}█{}", fgc(C_RED), RESET)
                } else {
                    format!("{}·{}", fgc(C_DIM), RESET)
                }
            })
            .collect();
        f.push(center(&row, width));
    }
    f.push_empty();

    let legend = format!(
        "{}· = skipped (97%){}  {}█ = written (3%){}",
        fgc(C_DIM),
        RESET,
        fgc(C_RED),
        RESET,
    );
    f.push(center(&legend, width));
    f.push_empty();
    f.push_empty();

    let metrics = format!(
        "  {}{}{}%{} skip rate    {}<{:.1}ms{} frame time    {}{}+{} components",
        BOLD,
        fgc(C_AMBER),
        skip,
        RESET,
        fgc(C_CYAN),
        frame_ms,
        RESET,
        fgc(C_GREEN),
        comp,
        RESET,
    );
    f.push(format!("  {}", center(&metrics, width)));
    f.push_empty();
    f.push_empty();

    let stages = [
        "React Tree",
        "Layout",
        "Cell Buffer",
        "Diff Engine",
        "Terminal",
    ];
    let pipe_top: String = stages
        .iter()
        .enumerate()
        .map(|(i, s)| {
            let on = i <= pipe % 5;
            let sep = if i > 0 {
                if on {
                    format!(" {}→{} ", fgc(C_CYAN), RESET)
                } else {
                    format!(" {}→{} ", DIM, RESET)
                }
            } else {
                String::new()
            };
            let bc = if on { fgc(C_CYAN) } else { fgc(C_DIM) };
            format!(
                "{}╭{}╮",
                sep,
                format!("{}{}{}", bc, "─".repeat(s.len() + 2), RESET)
            )
        })
        .collect();
    let pipe_mid: String = stages
        .iter()
        .enumerate()
        .map(|(i, s)| {
            let on = i <= pipe % 5;
            let sep = if i > 0 {
                if on {
                    format!(" {}→{} ", fgc(C_CYAN), RESET)
                } else {
                    format!(" {}→{} ", DIM, RESET)
                }
            } else {
                String::new()
            };
            if on {
                format!("{}│ {}{}{}{} │", sep, BOLD, fgc(C_CYAN), s, RESET)
            } else {
                format!("{}│ {}{}{} │", sep, DIM, s, RESET)
            }
        })
        .collect();
    let pipe_bot: String = stages
        .iter()
        .enumerate()
        .map(|(i, s)| {
            let on = i <= pipe % 5;
            let sep = if i > 0 {
                if on {
                    format!(" {}→{} ", fgc(C_CYAN), RESET)
                } else {
                    format!(" {}→{} ", DIM, RESET)
                }
            } else {
                String::new()
            };
            let bc = if on { fgc(C_CYAN) } else { fgc(C_DIM) };
            format!(
                "{}╰{}╯",
                sep,
                format!("{}{}{}", bc, "─".repeat(s.len() + 2), RESET)
            )
        })
        .collect();

    f.push(center(&pipe_top, width));
    f.push(center(&pipe_mid, width));
    f.push(center(&pipe_bot, width));
    f.push_empty();

    f.push(hline(C_ORANGE, width));
    f.push(footer(C_ORANGE, width));
    f
}

// ── Phase 3: Dashboard (two-column) ────────────────────────────
fn phase_dashboard(width: usize, height: usize, elapsed: f64) -> Frame {
    let progress = ((elapsed / 6.0) * 100.0).min(100.0) as usize;
    let cpu = (45.0 + (elapsed * 2.5).sin() * 12.0).round() as usize;
    let mem = (62.0 + (elapsed * 1.5).sin() * 8.0).round() as usize;
    let tok_in = (elapsed * 1500.0) as usize;
    let cc = cpu_color(cpu);
    let mc = mem_color(mem);

    let spark_data: Vec<f64> = (0..20)
        .map(|i| 40.0 + ((i as f64 + elapsed * 3.0) * 1.5).sin() * 20.0)
        .collect();
    let spark_w = (width / 2).saturating_sub(8).max(10);
    let spark = sparkline_str(&spark_data, spark_w);

    let half_w = width / 2;
    let bar_width = half_w.saturating_sub(6).max(10);
    let bar_filled = (progress as f64 / 100.0 * bar_width as f64).round() as usize;

    let spinner_frames = ["⣾", "⣽", "⣻", "⢿", "⡿", "⣟", "⣯", "⣷"];
    let spinner = spinner_frames[(elapsed * 8.0) as usize % spinner_frames.len()];

    // Left panel
    let mut left = Vec::new();
    left.push(format!("{}{}PERFORMANCE{}", BOLD, fgc(C_GREEN), RESET));
    left.push(String::new());
    left.push(format!("{}{}{}", fgc(C_GREEN), spark, RESET));
    left.push(String::new());
    left.push(format!(
        "{}FPS {}{}60{} {}│{} Cells {}{}10,000{} {}│{} Skip {}{}97%{}",
        fgc(C_DIM),
        BOLD,
        fgc(C_GREEN),
        RESET,
        fgc(C_DIM),
        RESET,
        BOLD,
        fgc(C_CYAN),
        RESET,
        fgc(C_DIM),
        RESET,
        BOLD,
        fgc(C_AMBER),
        RESET,
    ));
    left.push(String::new());
    left.push(format!("{}{}PROCESSES{}", BOLD, fgc(C_TEXT), RESET));
    left.push(format!("{}Process     CPU      MEM{}", fgc(C_DIM), RESET));
    for (name, c, m) in [
        ("node", "12.4%", "284M"),
        ("docker", "3.8%", "420M"),
        ("postgres", "2.1%", "156M"),
        ("redis", "0.8%", "64M"),
    ] {
        left.push(format!(
            "{}{:12}{}{}{}",
            fgc(C_TEXT),
            name,
            RESET,
            c,
            format!("{:>8}", m)
        ));
    }

    // Right panel
    let mut right = Vec::new();
    right.push(format!("{}{}BUILD{}", BOLD, fgc(C_GREEN), RESET));
    right.push(String::new());
    right.push(format!(
        "{}{}{}{}  {}%",
        fgc(C_GREEN),
        "█".repeat(bar_filled),
        fgc(C_DIM),
        "░".repeat(bar_width - bar_filled),
        progress
    ));
    right.push(String::new());
    right.push(format!(
        "{}✓ Scan codebase (847 files) 1240ms{}",
        fgc(C_GREEN),
        RESET
    ));
    right.push(format!("{}✓ Static analysis 2100ms{}", fgc(C_GREEN), RESET));
    right.push(format!("{}◉ Running test suite{}", fgc(C_AMBER), RESET));
    right.push(format!("{}○ Deploy to staging{}", fgc(C_DIM), RESET));
    right.push(String::new());
    right.push(format!(
        "{}● SSH Active{}  {}(12 themes){}",
        fgc(C_CYAN),
        RESET,
        fgc(C_DIM),
        RESET
    ));
    right.push(String::new());
    right.push(format!("{}{}SYSTEM{}", BOLD, fgc(C_TEXT), RESET));
    right.push(String::new());
    for (label, val, color) in [
        ("Renderer", "ACTIVE", C_GREEN),
        ("Diff", "97% skip", C_GREEN),
        ("Plugins", "3 loaded", C_CYAN),
        ("SSH", "2 sessions", C_GREEN),
    ] {
        right.push(format!(
            "{}{:12}{}{}{}{}{}",
            fgc(C_DIM),
            label,
            RESET,
            BOLD,
            fgc(color),
            val,
            RESET
        ));
    }
    right.push(String::new());
    right.push(format!(
        "{}● Online{}  {}● 3 alerts{}",
        fgc(C_GREEN),
        RESET,
        fgc(C_AMBER),
        RESET
    ));

    let max_left = left.iter().map(|l| vis_width(l)).max().unwrap_or(0);
    let left_w = (half_w - 3).max(max_left + 2);
    let total_rows = left.len().max(right.len());

    let mut body = Vec::new();
    for i in 0..total_rows {
        let l = left.get(i).map(|s| s.as_str()).unwrap_or("");
        let r = right.get(i).map(|s| s.as_str()).unwrap_or("");
        let lv = vis_width(l);
        let rv = vis_width(r);
        let lpad = left_w.saturating_sub(lv);
        let rpad = (width.saturating_sub(left_w + 3)).saturating_sub(rv);
        body.push(format!(
            "  {}{}{}{}│{} {}{}",
            l,
            " ".repeat(lpad),
            " ",
            fgc(C_DIM),
            RESET,
            r,
            " ".repeat(rpad.max(0)),
        ));
    }

    let mut f = Frame::new(BgPattern::Dots { spacing: 4 });

    f.push(format!(
        "  {}{}STORM DASHBOARD{} {}● LIVE{} {}{}{}  │  {}CPU {}{}{}%{}  │  {}MEM {}{}{}%{}",
        BOLD,
        fgc(C_GREEN),
        RESET,
        fgc(C_GREEN),
        RESET,
        fgc(C_GREEN),
        spinner,
        RESET,
        fgc(C_DIM),
        BOLD,
        fgc(cc),
        cpu,
        RESET,
        fgc(C_DIM),
        BOLD,
        fgc(mc),
        mem,
        RESET,
    ));
    f.push(hline(C_GREEN, width));
    f.push_empty();
    f.lines.extend(body);
    f.push_empty();
    f.push(hline(C_GREEN, width));
    f.push(format!(
        "  {}{}█◆◆█ storm{}  {}{:.1}K tok{} {}· ${:.3}{}",
        BOLD,
        fgc(C_GREEN),
        RESET,
        fgc(C_DIM),
        tok_in as f64 / 1000.0,
        RESET,
        fgc(C_DIM),
        tok_in as f64 * 0.000003,
        RESET,
    ));

    // Fill remaining height with empty lines for dot background
    while f.lines.len() < height - 1 {
        f.push_empty();
    }

    f
}

// ── Phase 4: Agent ──────────────────────────────────────────────
fn phase_agent(width: usize, height: usize, elapsed: f64) -> Frame {
    let agent_t = (elapsed * 1000.0) as u64;
    let agent_text = "Found the bug. The token refresh in auth.ts doesn't handle clock skew. Adding a 30s safety buffer and wrapping refresh in retry logic with exponential backoff.";
    let visible = ((elapsed / 5.0).min(1.0) * agent_text.len() as f64).round() as usize;
    let displayed = &agent_text[..visible.min(agent_text.len())];

    let spinner_frames = ["⣾", "⣽", "⣻", "⢿", "⡿", "⣟", "⣯", "⣷"];
    let spinner = spinner_frames[(elapsed * 8.0) as usize % spinner_frames.len()];

    let mut f = Frame::new(BgPattern::Dots { spacing: 4 });
    f.push(format!(
        "  {}{}AGENT SESSION{} {}{}{}  {}orc-1{}",
        BOLD,
        fgc(C_CYAN),
        RESET,
        fgc(C_CYAN),
        spinner,
        RESET,
        fgc(C_DIM),
        RESET,
    ));
    f.push(hline(C_CYAN, width));
    f.push_empty();

    f.push(format!(
        "     {}› {}{}Fix the token refresh bug in auth.ts{}",
        fgc(C_DIM),
        BOLD,
        fgc(C_TEXT),
        RESET,
    ));
    f.push_empty();
    f.push(format!(
        "     {}◆ {}{}{}",
        BOLD,
        fgc(C_CYAN),
        displayed,
        RESET
    ));
    f.push_empty();

    f.push(format!(
        "  {}✓ Reading src/auth.ts 340ms{}",
        fgc(C_GREEN),
        RESET
    ));
    if agent_t > 2000 {
        f.push(format!(
            "  {}✓ Analyzing token logic 1200ms{}",
            fgc(C_GREEN),
            RESET
        ));
    } else {
        f.push(format!(
            "  {}◉ Analyzing token logic{}",
            fgc(C_AMBER),
            RESET
        ));
    }
    if agent_t > 3500 {
        f.push(format!(
            "  {}✓ Generating patch 800ms{}",
            fgc(C_GREEN),
            RESET
        ));
    } else if agent_t > 2000 {
        f.push(format!("  {}◉ Generating patch{}", fgc(C_AMBER), RESET));
    } else {
        f.push(format!("  {}○ Generating patch{}", fgc(C_DIM), RESET));
    }

    f.push_empty();

    if agent_t > 3000 {
        f.push(format!("     {}src/auth.ts{}", fgc(C_DIM), RESET));
        f.push(format!(
            "     {}- if (Date.now() < token.expiresAt) {{{}",
            fgc(C_RED),
            RESET
        ));
        f.push(format!("     {}-   return token;{}", fgc(C_RED), RESET));
        f.push(format!(
            "     {}+ const BUFFER = 30_000;{}",
            fgc(C_GREEN),
            RESET
        ));
        f.push(format!(
            "     {}+ if (Date.now() < token.expiresAt - BUFFER) {{{}",
            fgc(C_GREEN),
            RESET
        ));
        f.push(format!("     {}+   return token;{}", fgc(C_GREEN), RESET));
        f.push(format!("     {}+ }}{}", fgc(C_GREEN), RESET));
        f.push(format!(
            "     {}+ for (let i = 0; i < 3; i++) {{{}",
            fgc(C_GREEN),
            RESET
        ));
        f.push(format!(
            "     {}+   try {{{} return await refresh(); }}{}",
            fgc(C_GREEN),
            fgc(C_GREEN),
            RESET
        ));
        f.push(format!(
            "     {}+   catch {{{} await sleep(1000 * (i+1)); }}{}",
            fgc(C_GREEN),
            fgc(C_GREEN),
            RESET
        ));
    }

    f.push_empty();
    f.push(hline(C_CYAN, width));
    f.push(format!(
        "  {}{}█◆◆█ storm agent{}  {}8.4K tok · $0.12 · {}{}{} 62%{}",
        BOLD,
        fgc(C_CYAN),
        RESET,
        fgc(C_DIM),
        fgc(C_CYAN),
        "████████░░",
        fgc(C_DIM),
        RESET,
    ));

    while f.lines.len() < height - 1 {
        f.push_empty();
    }

    f
}

// ── Phase 5: End ────────────────────────────────────────────────
fn phase_end(width: usize, height: usize, elapsed: f64) -> Frame {
    let end_t = elapsed * 1000.0;
    let mut f = Frame::new(BgPattern::None);
    let top = height.saturating_sub(18) / 2;
    for _ in 0..top {
        f.push_empty();
    }

    for l in &DIAMOND {
        f.push(center(&format!("{}{}{}", fgc(C_BLUE), BOLD, l), width));
    }
    f.push_empty();
    for l in &LOGO {
        f.push(center(&format!("{}{}{}", fgc(C_BLUE), BOLD, l), width));
    }
    f.push_empty();
    f.push_empty();

    if end_t > 500.0 {
        f.push(center(
            &format!(
                "{}{}Fast. Layered. Unstoppable.{}",
                BOLD,
                fgc(C_WHITE),
                RESET
            ),
            width,
        ));
    }
    f.push_empty();
    if end_t > 1200.0 {
        let stats = format!(
            "{}97 components{} {}·{} {}15 AI widgets{} {}·{} {}83 hooks{}",
            fgc(C_BLUE),
            RESET,
            fgc(C_DIM),
            RESET,
            fgc(C_CYAN),
            RESET,
            fgc(C_DIM),
            RESET,
            fgc(C_GREEN),
            RESET,
        );
        f.push(center(&stats, width));
    }

    for _ in 0..top {
        f.push_empty();
    }
    f.push(footer(C_BLUE, width));
    f
}

fn get_terminal_size() -> (usize, usize) {
    match crossterm::terminal::size() {
        Ok((w, h)) => (w as usize, h as usize),
        Err(_) => (80, 24),
    }
}

fn main() -> io::Result<()> {
    enable_raw_mode()?;
    let mut stdout = io::stdout();
    execute!(stdout, EnterAlternateScreen)?;
    write!(stdout, "{}\x1b[2J\x1b[H", HIDE_CURSOR)?;
    stdout.flush()?;

    let start = Instant::now();
    let frame_ms = 1000 / 30;

    loop {
        let elapsed = start.elapsed().as_secs_f64();
        let (width, height) = get_terminal_size();

        let phase = if elapsed < 4.0 {
            1
        } else if elapsed < 10.0 {
            2
        } else if elapsed < 16.0 {
            3
        } else if elapsed < 21.0 {
            4
        } else if elapsed < 24.0 {
            5
        } else {
            break;
        };

        let pe = match phase {
            1 => elapsed,
            2 => elapsed - 4.0,
            3 => elapsed - 10.0,
            4 => elapsed - 16.0,
            5 => elapsed - 21.0,
            _ => elapsed,
        };

        let frame = match phase {
            1 => phase_hero(width, height, pe),
            2 => phase_renderer(width, height, pe),
            3 => phase_dashboard(width, height, pe),
            4 => phase_agent(width, height, pe),
            5 => phase_end(width, height, pe),
            _ => phase_hero(width, height, pe),
        };
        write!(stdout, "{}", frame.render(width, height))?;
        stdout.flush()?;

        let deadline = Instant::now() + Duration::from_millis(frame_ms);
        while Instant::now() < deadline {
            if crossterm::event::poll(Duration::from_millis(16))? {
                if let Event::Key(key) = crossterm::event::read()? {
                    if key.code == KeyCode::Char('q')
                        || (key.code == KeyCode::Char('c')
                            && key.modifiers.contains(KeyModifiers::CONTROL))
                    {
                        write!(stdout, "{}{}", SHOW_CURSOR, RESET)?;
                        execute!(stdout, LeaveAlternateScreen)?;
                        disable_raw_mode()?;
                        return Ok(());
                    }
                }
            }
        }
    }

    write!(stdout, "{}{}", SHOW_CURSOR, RESET)?;
    execute!(stdout, LeaveAlternateScreen)?;
    disable_raw_mode()?;
    Ok(())
}
