//! Storm Ops — AI Operations Center dashboard.
//!
//! Splash screen then multi-panel dashboard with live data simulation.
//! Usage: cargo run --example storm_ops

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

struct AgentState {
    name: &'static str,
    phases: Vec<&'static str>,
    current_phase: usize,
}

struct OpsState {
    agents: Vec<AgentState>,
    cpu: f64,
    mem: f64,
    gpu: f64,
    cpu_hist: Vec<f64>,
    mem_hist: Vec<f64>,
    events: Vec<(String, &'static str)>,
    input_tokens: f64,
    output_tokens: f64,
    cost: f64,
    elapsed_s: f64,
}

fn bar(val: f64, max_val: f64, width: usize, color: &str) -> String {
    let filled = ((val / max_val) * width as f64) as usize;
    format!(
        "{}{}{}{:<width$}{}",
        fg(color),
        "█".repeat(filled.min(width)),
        fg("#333"),
        "░".repeat(width.saturating_sub(filled)),
        RESET,
        width = width
    )
}

fn sparkline(data: &[f64], width: usize) -> String {
    let chars = ['▁', '▂', '▃', '▄', '▅', '▆', '▇', '█'];
    if data.is_empty() {
        return String::new();
    }
    let min = data.iter().cloned().fold(f64::INFINITY, f64::min);
    let max = data.iter().cloned().fold(f64::NEG_INFINITY, f64::max);
    let range = max - min;
    let last = data.len().min(width);
    data[data.len().saturating_sub(last)..]
        .iter()
        .map(|v| {
            let idx = if range > 0.0 {
                ((v - min) / range * 7.0) as usize
            } else {
                3
            };
            chars[idx.min(7)]
        })
        .collect()
}

fn main() -> io::Result<()> {
    enable_raw_mode()?;
    let mut stdout = io::stdout();
    execute!(stdout, EnterAlternateScreen)?;
    let (w, h) = crossterm::terminal::size()?;

    let start = Instant::now();
    let mut phase = 0u8;
    let mut last_tick = Instant::now();

    let mut state = OpsState {
        agents: vec![
            AgentState {
                name: "auth-refactor",
                phases: vec!["scan", "read", "analyze", "edit", "test", "complete"],
                current_phase: 0,
            },
            AgentState {
                name: "perf-optimization",
                phases: vec!["profile", "identify", "rewrite", "benchmark"],
                current_phase: 0,
            },
            AgentState {
                name: "docs-gen",
                phases: vec!["scan", "generate", "format", "complete"],
                current_phase: 0,
            },
        ],
        cpu: 55.0,
        mem: 3.8,
        gpu: 72.0,
        cpu_hist: vec![55.0, 60.0, 58.0, 62.0, 55.0, 70.0, 65.0],
        mem_hist: vec![3.8, 3.9, 3.9, 4.0, 4.0, 4.1, 4.1],
        events: vec![
            ("Storm Ops initialized".into(), "info"),
            ("3 agents registered".into(), "info"),
        ],
        input_tokens: 24500.0,
        output_tokens: 8200.0,
        cost: 4.80,
        elapsed_s: 0.0,
    };

    loop {
        let elapsed = start.elapsed().as_millis() as u64;

        if phase == 0 && elapsed > 1500 {
            phase = 1;
        }

        if phase == 1 && last_tick.elapsed() > Duration::from_millis(800) {
            last_tick = Instant::now();
            state.elapsed_s = elapsed as f64 / 1000.0;

            for agent in &mut state.agents {
                let chance = match agent.name {
                    "docs-gen" => 0.60,
                    "auth-refactor" => 0.35,
                    _ => 0.22,
                };
                if agent.current_phase < agent.phases.len() - 1 && rand_like() < chance {
                    let completed = agent.phases[agent.current_phase];
                    agent.current_phase += 1;
                    state
                        .events
                        .push((format!("{} completed {}", agent.name, completed), "success"));
                }
            }

            state.cpu = (state.cpu + (rand_like() - 0.5) * 10.0).clamp(15.0, 95.0);
            state.mem = (state.mem + 0.01 + rand_like() * 0.02).min(7.8);
            state.gpu = (state.gpu + (rand_like() - 0.5) * 16.0).clamp(20.0, 98.0);
            state.cpu_hist.push(state.cpu);
            state.mem_hist.push(state.mem);
            if state.cpu_hist.len() > 30 {
                state.cpu_hist.remove(0);
            }
            if state.mem_hist.len() > 30 {
                state.mem_hist.remove(0);
            }

            state.input_tokens += 150.0 * rand_like();
            state.output_tokens += 50.0 * rand_like();
            state.cost += 0.02 * rand_like();

            if state.events.len() > 20 {
                state.events.remove(0);
            }
        }

        let mut lines: Vec<String> = Vec::new();

        match phase {
            0 => {
                let pad_top = (h as usize).saturating_sub(6) / 2;
                for _ in 0..pad_top {
                    lines.push(String::new());
                }
                lines.push(format!("  {}{}◆ storm ops{}", BOLD, fg("#82AAFF"), RESET));
                lines.push(format!("  {}AI Operations Center{}", fg("#C0CAF5"), RESET));
                lines.push(format!("  {}3 agents · demo-coder{}", fg("#565F89"), RESET));
            }
            1 => {
                lines.push(format!(
                    "{}{}◆ storm ops{} {}│{} {:.0}s  CPU {:.0}%  MEM {:.1}GB  GPU {:.0}%",
                    BOLD,
                    fg("#82AAFF"),
                    RESET,
                    fg("#565F89"),
                    RESET,
                    state.elapsed_s,
                    state.cpu,
                    state.mem,
                    state.gpu
                ));

                lines.push(format!("{}{}{}", DIM, "─".repeat(w as usize), RESET));

                let left_w = (w as usize) / 2 - 1;
                let right_w = w as usize - left_w - 3;

                let panel_h = (h as usize).saturating_sub(4) / 2;

                // Agent panel
                lines.push(format!("{}{}AGENTS{}", BOLD, fg("#82AAFF"), RESET));
                for agent in &state.agents {
                    let status = if agent.current_phase >= agent.phases.len() - 1 {
                        "✓"
                    } else {
                        "⠋"
                    };
                    let status_color = if agent.current_phase >= agent.phases.len() - 1 {
                        "#9ECE6A"
                    } else {
                        "#E0AF68"
                    };
                    lines.push(format!(
                        "  {}{}{} {} {}",
                        fg(status_color),
                        status,
                        RESET,
                        fg("#C0CAF5"),
                        agent.name
                    ));
                    for (i, p) in agent.phases.iter().enumerate() {
                        let (icon, color) = if i < agent.current_phase {
                            ("✓", "#9ECE6A")
                        } else if i == agent.current_phase {
                            ("●", "#E0AF68")
                        } else {
                            ("○", "#565F89")
                        };
                        lines.push(format!("    {}{}{} {}", fg(color), icon, RESET, p));
                    }
                }

                // Resource panel
                lines.push(String::new());
                lines.push(format!("{}{}RESOURCES{}", BOLD, fg("#82AAFF"), RESET));
                lines.push(format!("  CPU  {}", bar(state.cpu, 100.0, 20, "#FF8800")));
                lines.push(format!(
                    "  {}{}{}",
                    fg("#565F89"),
                    sparkline(&state.cpu_hist, 30),
                    RESET
                ));
                lines.push(format!("  MEM  {}", bar(state.mem, 8.0, 20, "#50C878")));
                lines.push(format!("  GPU  {}", bar(state.gpu, 100.0, 20, "#82AAFF")));

                // Event log
                lines.push(String::new());
                lines.push(format!("{}{}EVENTS{}", BOLD, fg("#82AAFF"), RESET));
                for (text, level) in state
                    .events
                    .iter()
                    .rev()
                    .take(panel_h.saturating_sub(lines.len()))
                {
                    let color = match *level {
                        "success" => "#9ECE6A",
                        "warn" => "#E0AF68",
                        "error" => "#F7768E",
                        _ => "#565F89",
                    };
                    lines.push(format!("  {}•{} {}", fg(color), RESET, text));
                }

                let remaining = (h as usize).saturating_sub(lines.len() + 2);
                for _ in 0..remaining {
                    lines.push(String::new());
                }

                // Footer
                lines.push(format!("{}{}{}", DIM, "─".repeat(w as usize), RESET));
                lines.push(format!(
                    "  {}tokens: {:.0}k in / {:.0}k out{} {}│{} {}${:.2}{}",
                    fg("#565F89"),
                    state.input_tokens / 1000.0,
                    state.output_tokens / 1000.0,
                    RESET,
                    fg("#565F89"),
                    RESET,
                    fg("#82AAFF"),
                    state.cost,
                    RESET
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
                    _ => {}
                }
            }
        }
    }

    execute!(stdout, LeaveAlternateScreen)?;
    disable_raw_mode()?;
    Ok(())
}

fn rand_like() -> f64 {
    let ns = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap_or_default()
        .subsec_nanos();
    (ns as f64 / u32::MAX as f64)
}
