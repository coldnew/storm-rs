//! Storm Code — Interactive coding assistant chat interface.
//!
//! Faithful port of storm/examples/storm-code/ with:
//! - Dark/light theme toggle (Ctrl+T)
//! - Rotating 3D diamond welcome screen
//! - Rich message types (user, assistant, thinking, tool call/return, memory op, system)
//! - Mock simulation with word-by-word streaming
//! - Tool approval prompts (y/n/a)
//! - Slash commands (/help, /clear, /exit, etc.)
//! - Diff rendering (+/- lines colored)
//! - Header bar with status indicator
//!
//! Usage: cargo run --example storm_code

use crossterm::{
    event::{Event, KeyCode, KeyModifiers},
    execute,
    terminal::{disable_raw_mode, enable_raw_mode, EnterAlternateScreen, LeaveAlternateScreen},
};
use std::io::{self, Write};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

const RESET: &str = "\x1b[0m";
const BOLD: &str = "\x1b[1m";
const DIM: &str = "\x1b[2m";
const ITALIC: &str = "\x1b[3m";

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

// ── Theme ──────────────────────────────────────────────────────────────────

struct Theme {
    arc: &'static str,
    text: &'static str,
    dim: &'static str,
    success: &'static str,
    error: &'static str,
    warning: &'static str,
    user_bg: &'static str,
    user_text: &'static str,
    name: &'static str,
}

const DARK: Theme = Theme {
    arc: "#82AAFF",
    text: "#C0CAF5",
    dim: "#565F89",
    success: "#9ECE6A",
    error: "#F7768E",
    warning: "#E0AF68",
    user_bg: "#1E2030",
    user_text: "#FFFFFF",
    name: "dark",
};

const LIGHT: Theme = Theme {
    arc: "#3B6FD4",
    text: "#24292E",
    dim: "#8B949E",
    success: "#2DA44E",
    error: "#CF222E",
    warning: "#BF8700",
    user_bg: "#F0F4FF",
    user_text: "#1B1F24",
    name: "light",
};

// ── Logo Frames ────────────────────────────────────────────────────────────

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
        "  ▓▒  ▒█  ",
        "▓▒  ◆◆  ▒█",
        "  ▓▒  ▒█  ",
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
        "  █▒  ▒▓  ",
        "█▒  ◆◆  ▒▓",
        "  █▒  ▒▓  ",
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
        "  █▓  ▓█  ",
        "█▓  ◆◆  ▓█",
        "  █▓  ▓█  ",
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

// ── Message Types ──────────────────────────────────────────────────────────

#[derive(Clone, Debug)]
enum MessageType {
    User,
    Assistant,
    Thinking,
    FunctionCall,
    FunctionReturn,
    MemoryOp,
    System,
}

#[derive(Clone, Debug)]
struct Message {
    id: usize,
    msg_type: MessageType,
    content: String,
    tool_name: Option<String>,
    tool_params: Option<String>,
    memory_action: Option<String>,
    risk_level: Option<String>,
    timestamp: u64,
}

static mut NEXT_ID: usize = 1;
fn make_id() -> usize {
    unsafe {
        let id = NEXT_ID;
        NEXT_ID += 1;
        id
    }
}

// ── Slash Commands ─────────────────────────────────────────────────────────

#[derive(Clone)]
struct SlashCommand {
    name: &'static str,
    description: &'static str,
}

const SLASH_COMMANDS: &[SlashCommand] = &[
    SlashCommand {
        name: "/compact",
        description: "Compact conversation history",
    },
    SlashCommand {
        name: "/memory",
        description: "Show memory usage and entries",
    },
    SlashCommand {
        name: "/model",
        description: "Show or switch the current model",
    },
    SlashCommand {
        name: "/new",
        description: "Create a new conversation session",
    },
    SlashCommand {
        name: "/context",
        description: "Show context window usage",
    },
    SlashCommand {
        name: "/clear",
        description: "Clear the screen",
    },
    SlashCommand {
        name: "/help",
        description: "Show all available commands",
    },
    SlashCommand {
        name: "/cost",
        description: "Show estimated cost breakdown",
    },
    SlashCommand {
        name: "/doctor",
        description: "Run diagnostics",
    },
    SlashCommand {
        name: "/exit",
        description: "Exit the application",
    },
];

fn execute_slash_command(input: &str) -> String {
    let cmd = input.trim();
    match cmd {
        "/compact" => "Compacted conversation: 24 messages -> 8 summary messages. Saved 3,200 tokens.".into(),
        "/memory" => "Memory:\n  Conversation: 24 messages (8,550 tokens)\n  Pinned: 2 messages\n  Compacted: 0 times".into(),
        "/model" => "Current model: demo-coder\nAvailable: demo-coder, demo-small, demo-chat".into(),
        "/new" => "Created new session. Conversation history cleared.".into(),
        "/context" => "Context Window:\n  Used: 12,450 / 128,000 tokens (9.7%)\n  System: 2,100 tokens\n  History: 8,550 tokens".into(),
        "/clear" => "Screen cleared.".into(),
        "/cost" => "Cost Breakdown:\n  Input tokens:  8,200 x $0.015/1K = $0.12\n  Output tokens: 4,250 x $0.075/1K = $0.32\n  Total: $0.44".into(),
        "/doctor" => "Diagnostics:\n  Model: OK (demo-coder, connected)\n  Tools: OK (8 tools registered)\n  Context: OK (9.7% used)\n  Status: Healthy".into(),
        "/help" => {
            let mut out = "Commands:\n".to_string();
            for cmd in SLASH_COMMANDS {
                out.push_str(&format!("  {:<16} — {}\n", cmd.name, cmd.description));
            }
            out
        }
        "/exit" => "Goodbye!".into(),
        _ => format!("Unknown command: {}. Type /help for available commands.", cmd),
    }
}

fn filter_commands(partial: &str) -> Vec<&'static SlashCommand> {
    let lower = partial.to_lowercase();
    let lower = lower.strip_prefix('/').unwrap_or(&lower);
    if lower.is_empty() {
        return SLASH_COMMANDS.iter().collect();
    }
    SLASH_COMMANDS
        .iter()
        .filter(|c| c.name[1..].starts_with(&lower as &str))
        .collect()
}

// ── Response Templates ────────────────────────────────────────────────────

#[derive(Clone, Debug)]
enum StepKind {
    Thinking,
    MemoryOp,
    FunctionCall,
    FunctionReturn,
    Response,
}

#[derive(Clone, Debug)]
struct ResponseStep {
    kind: StepKind,
    content: String,
    memory_action: Option<String>,
    tool_name: Option<String>,
    tool_params: Option<String>,
    risk_level: Option<String>,
}

#[derive(Clone)]
struct ResponseTemplate {
    keywords: &'static [&'static str],
    steps: Vec<ResponseStep>,
}

fn build_templates() -> Vec<ResponseTemplate> {
    vec![
        ResponseTemplate {
            keywords: &["fix", "bug", "memory leak", "leak", "broken", "crash", "error", "fail", "issue"],
            steps: vec![
                ResponseStep {
                    kind: StepKind::Thinking,
                    content: "The user is reporting a bug — likely a memory leak or resource cleanup issue. I should look at the session management and rate limiting code first, since those are common places where subscriptions are created but never torn down. Let me read both files and trace the lifecycle.".into(),
                    ..Default::default()
                },
                ResponseStep {
                    kind: StepKind::FunctionCall,
                    content: "Reading session manager".into(),
                    tool_name: Some("read_file".into()),
                    tool_params: Some("path: src/auth/session.ts".into()),
                    risk_level: Some("low".into()),
                    ..Default::default()
                },
                ResponseStep {
                    kind: StepKind::FunctionReturn,
                    content: "```typescript\nexport class SessionManager {\n  private sessions = new Map<string, Session>();\n  private emitter = new EventEmitter();\n\n  onExpiry(cb: (s: Session) => void): void {\n    this.emitter.on(\"session:expired\", cb);\n  }\n\n  startCleanupTimer(): void {\n    setInterval(() => { /* cleanup */ }, 30_000);\n  }\n}\n```".into(),
                    ..Default::default()
                },
                ResponseStep {
                    kind: StepKind::FunctionCall,
                    content: "Fixing session.ts — adding cleanup and unsubscribe".into(),
                    tool_name: Some("edit_file".into()),
                    tool_params: Some("path: src/auth/session.ts".into()),
                    risk_level: Some("medium".into()),
                    ..Default::default()
                },
                ResponseStep {
                    kind: StepKind::FunctionReturn,
                    content: "@@ -12,8 +12,12 @@\n-  onExpiry(cb: (s: Session) => void): void {\n-    this.emitter.on(\"session:expired\", cb);\n-  }\n+  onExpiry(cb: (s: Session) => void): () => void {\n+    this.emitter.on(\"session:expired\", cb);\n+    return () => this.emitter.off(\"session:expired\", cb);\n+  }\n+\n-  startCleanupTimer(): void {\n-    setInterval(() => {\n+  private cleanupTimer: ReturnType<typeof setInterval> | null = null;\n+\n+  startCleanupTimer(): void {\n+    this.cleanupTimer = setInterval(() => {".into(),
                    ..Default::default()
                },
                ResponseStep {
                    kind: StepKind::FunctionCall,
                    content: "Running auth tests".into(),
                    tool_name: Some("bash".into()),
                    tool_params: Some("command: npm test -- --grep auth".into()),
                    risk_level: Some("low".into()),
                    ..Default::default()
                },
                ResponseStep {
                    kind: StepKind::FunctionReturn,
                    content: " ✓ SessionManager > creates session with valid TTL (2ms)\n ✓ SessionManager > expires sessions after TTL (31ms)\n ✓ SessionManager > onExpiry returns unsubscribe (1ms)\n ✓ TokenBucket > stop() clears interval (1ms)\n\nTest Files  2 passed (2)\n     Tests  5 passed (5)".into(),
                    ..Default::default()
                },
                ResponseStep {
                    kind: StepKind::Response,
                    content: "Found and fixed **two memory leaks** in the auth module:\n\n### `src/auth/session.ts`\n- `onExpiry()` now returns an unsubscribe function\n- `startCleanupTimer()` stores the interval handle for cleanup\n\n### `src/auth/rateLimit.ts`\n- Added `stop()` method to clear the refill interval\n\nAll 5 auth tests pass. The key pattern: **every `setInterval` needs a corresponding cleanup path**.".into(),
                    ..Default::default()
                },
            ],
        },
        ResponseTemplate {
            keywords: &["test", "run", "check", "execute", "bash", "shell"],
            steps: vec![
                ResponseStep {
                    kind: StepKind::Thinking,
                    content: "The user wants to run tests. I should check the test script first, then execute it with verbose output.".into(),
                    ..Default::default()
                },
                ResponseStep {
                    kind: StepKind::FunctionCall,
                    content: "Running test suite".into(),
                    tool_name: Some("bash".into()),
                    tool_params: Some("command: npm test".into()),
                    risk_level: Some("medium".into()),
                    ..Default::default()
                },
                ResponseStep {
                    kind: StepKind::FunctionReturn,
                    content: " ✓ src/core/guards.test.ts (8 tests) 12ms\n ✓ src/reconciler/render.test.ts (14 tests) 45ms\n ✓ src/layout/flexbox.test.ts (22 tests) 31ms\n ✓ src/components/Box.test.ts (11 tests) 8ms\n ✗ src/auth/rateLimit.test.ts (4 tests | 1 failed) 2011ms\n\nTest Files  8 passed | 1 failed (9)\n     Tests  95 passed | 1 failed (96)".into(),
                    ..Default::default()
                },
                ResponseStep {
                    kind: StepKind::Response,
                    content: "**95/96 tests pass**, with one failure:\n\n```\n✗ TokenBucket > rejects when exhausted\n  Expected: false  Received: true\n```\n\nThe `consume()` call is returning `true` when the bucket should be empty. Want me to patch the test?".into(),
                    ..Default::default()
                },
            ],
        },
        ResponseTemplate {
            keywords: &["search", "find", "where", "grep", "locate"],
            steps: vec![
                ResponseStep {
                    kind: StepKind::Thinking,
                    content: "The user wants to find something in the codebase. I'll search across TypeScript files.".into(),
                    ..Default::default()
                },
                ResponseStep {
                    kind: StepKind::FunctionCall,
                    content: "Searching for pattern".into(),
                    tool_name: Some("search_files".into()),
                    tool_params: Some("pattern: Result<.*,.*Error> in src/".into()),
                    risk_level: Some("low".into()),
                    ..Default::default()
                },
                ResponseStep {
                    kind: StepKind::FunctionReturn,
                    content: "src/core/result.ts:14       export type Result<T, E = Error>\nsrc/planes/governance.ts:31 evaluate(): Result<Decision, GovernanceError>\nsrc/planes/evidence.ts:18   record(): Result<ArtifactId, EvidenceError>\nsrc/planes/memory.ts:44     recall(): Result<MemorySlot, MemoryError>\nsrc/planes/auth.ts:22       authorize(): Result<Grant, AuthError>\n\n9 matches across 9 files".into(),
                    ..Default::default()
                },
                ResponseStep {
                    kind: StepKind::Response,
                    content: "Found **9 usages** of `Result<T, Error>` across the codebase. Every plane method returns a typed `Result` — no thrown exceptions at the plane boundary. Want me to trace a specific flow?".into(),
                    ..Default::default()
                },
            ],
        },
        ResponseTemplate {
            keywords: &["explain", "what", "how", "why", "describe"],
            steps: vec![
                ResponseStep {
                    kind: StepKind::Thinking,
                    content: "The user wants an explanation. Let me read the relevant source code.".into(),
                    ..Default::default()
                },
                ResponseStep {
                    kind: StepKind::FunctionCall,
                    content: "Reading source for context".into(),
                    tool_name: Some("read_file".into()),
                    tool_params: Some("path: src/reconciler/render.ts".into()),
                    risk_level: Some("low".into()),
                    ..Default::default()
                },
                ResponseStep {
                    kind: StepKind::FunctionReturn,
                    content: "```typescript\nexport function render(rootFiber: Fiber, terminal: Terminal): void {\n  const tree = reconcile(rootFiber);\n  const layout = layoutFlexbox(tree, terminal.width, terminal.height);\n  const buffer = new ScreenBuffer(terminal.width, terminal.height);\n  paintToBuffer(layout, buffer);\n  const diff = DiffRenderer.diff(previousBuffer, buffer);\n  terminal.write(diff.toAnsiSequence());\n}\n```".into(),
                    ..Default::default()
                },
                ResponseStep {
                    kind: StepKind::Response,
                    content: "The renderer works in **4 phases** per frame:\n\n1. **Reconcile** — React fiber tree diffing\n2. **Layout** — Custom pure-TypeScript flexbox\n3. **Paint** — Each node into a ScreenBuffer cell grid\n4. **Diff** — Only changed cells get written to terminal\n\nThis is why Storm can hit **18K FPS** on synthetic benchmarks.".into(),
                    ..Default::default()
                },
            ],
        },
        ResponseTemplate {
            keywords: &["hello", "hi", "hey", "howdy"],
            steps: vec![
                ResponseStep {
                    kind: StepKind::Thinking,
                    content: "The user is greeting me. Let me scan the project structure.".into(),
                    ..Default::default()
                },
                ResponseStep {
                    kind: StepKind::FunctionCall,
                    content: "Scanning project".into(),
                    tool_name: Some("bash".into()),
                    tool_params: Some("command: find src/ -name '*.ts' | head -10".into()),
                    risk_level: Some("low".into()),
                    ..Default::default()
                },
                ResponseStep {
                    kind: StepKind::FunctionReturn,
                    content: "src/index.ts\nsrc/components/Box.tsx\nsrc/components/Text.tsx\nsrc/reconciler/render.ts\n... +84 files".into(),
                    ..Default::default()
                },
                ResponseStep {
                    kind: StepKind::Response,
                    content: "Hey! I'm Storm. I've scanned your project — **91 TypeScript files** in `src/`.\n\nHere's what I can help with:\n- **Read & analyze** any file\n- **Edit code** with targeted replacements\n- **Run commands** like tests, builds\n- **Search** across the codebase\n\nTry: `fix the bug in auth` or `run the tests`".into(),
                    ..Default::default()
                },
            ],
        },
        ResponseTemplate {
            keywords: &[],
            steps: vec![
                ResponseStep {
                    kind: StepKind::Thinking,
                    content: "Let me analyze the request and search for relevant code.".into(),
                    ..Default::default()
                },
                ResponseStep {
                    kind: StepKind::FunctionCall,
                    content: "Searching codebase".into(),
                    tool_name: Some("search_files".into()),
                    tool_params: Some("pattern: relevant code in src/".into()),
                    risk_level: Some("low".into()),
                    ..Default::default()
                },
                ResponseStep {
                    kind: StepKind::FunctionReturn,
                    content: "src/components/ChatInput.tsx:42  // relevant handler\nsrc/reconciler/render.ts:118     // relevant setup\nsrc/hooks/useInput.ts:21        // relevant hook".into(),
                    ..Default::default()
                },
                ResponseStep {
                    kind: StepKind::Response,
                    content: "I found 3 relevant files. Here's my analysis:\n\n- `ChatInput.tsx` handles all text input with undo/redo\n- `render.ts` manages the React reconciler lifecycle\n- `useInput.ts` provides the keyboard event hook\n\nWould you like me to look deeper?".into(),
                    ..Default::default()
                },
            ],
        },
    ]
}

impl Default for ResponseStep {
    fn default() -> Self {
        ResponseStep {
            kind: StepKind::Thinking,
            content: String::new(),
            memory_action: None,
            tool_name: None,
            tool_params: None,
            risk_level: None,
        }
    }
}

fn find_template(input: &str, templates: &[ResponseTemplate]) -> usize {
    let lower = input.to_lowercase();
    let mut best = templates.len() - 1;
    let mut best_score = 0;
    for (i, t) in templates.iter().enumerate() {
        let score = t.keywords.iter().filter(|k| lower.contains(**k)).count();
        if score > best_score {
            best_score = score;
            best = i;
        }
    }
    best
}

// ── Simulator ──────────────────────────────────────────────────────────────

#[derive(Clone, Debug)]
enum SimEvent {
    Thinking(String),
    MemoryOp {
        action: String,
        content: String,
    },
    ToolCall {
        name: String,
        params: String,
        risk: String,
        needs_approval: bool,
    },
    ToolResult(String),
    Response(String),
    Complete,
}

struct Simulator {
    events: Arc<Mutex<Vec<SimEvent>>>,
    cancelled: Arc<Mutex<bool>>,
    thread_handle: Option<std::thread::JoinHandle<()>>,
}

impl Simulator {
    fn start(input: String, templates: Vec<ResponseTemplate>) -> Self {
        let events: Arc<Mutex<Vec<SimEvent>>> = Arc::new(Mutex::new(Vec::new()));
        let cancelled = Arc::new(Mutex::new(false));
        let events_clone = events.clone();
        let cancelled_clone = cancelled.clone();

        let handle = std::thread::spawn(move || {
            let idx = find_template(&input, &templates);
            let steps = templates[idx].steps.clone();

            for step in steps {
                if *cancelled_clone.lock().unwrap() {
                    break;
                }
                std::thread::sleep(Duration::from_millis(300));

                match step.kind {
                    StepKind::Thinking => {
                        let words: Vec<&str> = step.content.split(' ').collect();
                        let mut accumulated = String::new();
                        for (i, word) in words.iter().enumerate() {
                            if *cancelled_clone.lock().unwrap() {
                                break;
                            }
                            if i > 0 {
                                accumulated.push(' ');
                            }
                            accumulated.push_str(word);
                            events_clone
                                .lock()
                                .unwrap()
                                .push(SimEvent::Thinking(accumulated.clone()));
                            std::thread::sleep(Duration::from_millis(40));
                        }
                    }
                    StepKind::MemoryOp => {
                        events_clone.lock().unwrap().push(SimEvent::MemoryOp {
                            action: step.memory_action.unwrap_or_else(|| "memory_append".into()),
                            content: step.content,
                        });
                    }
                    StepKind::FunctionCall => {
                        let risk = step.risk_level.unwrap_or_else(|| "low".into());
                        let needs_approval = risk != "low";
                        events_clone.lock().unwrap().push(SimEvent::ToolCall {
                            name: step.tool_name.unwrap_or_default(),
                            params: step.tool_params.unwrap_or_default(),
                            risk,
                            needs_approval,
                        });
                    }
                    StepKind::FunctionReturn => {
                        events_clone
                            .lock()
                            .unwrap()
                            .push(SimEvent::ToolResult(step.content));
                    }
                    StepKind::Response => {
                        let words: Vec<&str> = step.content.split(' ').collect();
                        let mut accumulated = String::new();
                        for (i, word) in words.iter().enumerate() {
                            if *cancelled_clone.lock().unwrap() {
                                break;
                            }
                            if i > 0 {
                                accumulated.push(' ');
                            }
                            accumulated.push_str(word);
                            events_clone
                                .lock()
                                .unwrap()
                                .push(SimEvent::Response(accumulated.clone()));
                            std::thread::sleep(Duration::from_millis(35));
                        }
                    }
                }
            }

            events_clone.lock().unwrap().push(SimEvent::Complete);
        });

        Simulator {
            events,
            cancelled,
            thread_handle: Some(handle),
        }
    }

    fn cancel(&mut self) {
        *self.cancelled.lock().unwrap() = true;
    }

    fn drain_events(&self) -> Vec<SimEvent> {
        let mut events = self.events.lock().unwrap();
        let drained = events.drain(..).collect();
        drained
    }
}

impl Drop for Simulator {
    fn drop(&mut self) {
        *self.cancelled.lock().unwrap() = true;
        if let Some(h) = self.thread_handle.take() {
            let _ = h.join();
        }
    }
}

// ── Tool Approval ──────────────────────────────────────────────────────────

#[derive(Clone, Debug)]
struct PendingApproval {
    tool_name: String,
    tool_params: String,
    risk_level: String,
}

// ── Rendering Helpers ──────────────────────────────────────────────────────

fn render_diff_line(line: &str, theme: &Theme) -> String {
    if line.starts_with("@@") {
        format!("{}{}{}", fg(theme.arc), line, RESET)
    } else if line.starts_with('+') {
        format!("{}{}{}", fg(theme.success), line, RESET)
    } else if line.starts_with('-') {
        format!("{}{}{}", fg(theme.error), line, RESET)
    } else {
        format!("{}{}{}", fg(theme.dim), line, RESET)
    }
}

fn format_tool_verb(tool_name: &str, tool_params: &str) -> (String, String) {
    match tool_name {
        "read_file" => ("Read".into(), tool_params.replace("path: ", "")),
        "edit_file" => ("Edit".into(), tool_params.replace("path: ", "")),
        "bash" => ("Run".into(), tool_params.replace("command: ", "")),
        "search_files" => ("Search".into(), tool_params.replace("pattern: ", "")),
        _ => (tool_name.into(), tool_params.to_string()),
    }
}

fn word_wrap(text: &str, max_width: usize) -> Vec<String> {
    let mut lines = Vec::new();
    for paragraph in text.split('\n') {
        if paragraph.is_empty() {
            lines.push(String::new());
            continue;
        }
        let mut current = String::new();
        for word in paragraph.split_whitespace() {
            if current.is_empty() {
                current = word.to_string();
            } else if current.len() + 1 + word.len() <= max_width {
                current.push(' ');
                current.push_str(word);
            } else {
                lines.push(current);
                current = word.to_string();
            }
        }
        if !current.is_empty() {
            lines.push(current);
        }
    }
    lines
}

// ── Main Application ───────────────────────────────────────────────────────

fn main() -> io::Result<()> {
    enable_raw_mode()?;
    let mut stdout = io::stdout();
    execute!(stdout, EnterAlternateScreen)?;
    let (w, h) = crossterm::terminal::size()?;

    let start = Instant::now();
    let mut phase: u8 = 0;
    let mut logo_frame: usize = 0;
    let mut theme_idx: usize = 0;
    let themes = [&DARK, &LIGHT];
    let model = "demo-coder";

    let mut messages: Vec<Message> = vec![Message {
        id: make_id(),
        msg_type: MessageType::System,
        content: format!(
            "storm {} · {}",
            model,
            std::env::current_dir().unwrap_or_default().display()
        ),
        tool_name: None,
        tool_params: None,
        memory_action: None,
        risk_level: None,
        timestamp: 0,
    }];

    let mut input_buf = String::new();
    let mut scroll_offset: usize = 0;
    let mut is_streaming = false;
    let mut streaming_text = String::new();
    let mut streaming_is_thinking = true;
    let mut pending_approval: Option<PendingApproval> = None;
    let mut always_approved: Vec<String> = Vec::new();
    let mut show_commands = false;
    let mut sim: Option<Simulator> = None;
    let templates = build_templates();
    let mut status_text = "● ready".to_string();

    loop {
        let elapsed = start.elapsed().as_millis() as u64;
        let theme = themes[theme_idx];
        let width = w as usize;
        let height = h as usize;

        if phase == 0 && elapsed > 3000 {
            phase = 1;
        }

        // Process simulator events
        if let Some(ref simulator) = sim {
            let events = simulator.drain_events();
            for event in events {
                match event {
                    SimEvent::Thinking(text) => {
                        streaming_is_thinking = true;
                        streaming_text = text;
                        status_text = "● working".into();
                    }
                    SimEvent::MemoryOp { action, content } => {
                        streaming_text.clear();
                        messages.push(Message {
                            id: make_id(),
                            msg_type: MessageType::MemoryOp,
                            content,
                            tool_name: None,
                            tool_params: None,
                            memory_action: Some(action),
                            risk_level: None,
                            timestamp: elapsed,
                        });
                    }
                    SimEvent::ToolCall {
                        name,
                        params,
                        risk,
                        needs_approval,
                    } => {
                        streaming_text.clear();
                        messages.push(Message {
                            id: make_id(),
                            msg_type: MessageType::FunctionCall,
                            content: format!(
                                "{} {}",
                                if needs_approval {
                                    "Requesting approval"
                                } else {
                                    "Auto-approved"
                                },
                                &name
                            ),
                            tool_name: Some(name.clone()),
                            tool_params: Some(params.clone()),
                            memory_action: None,
                            risk_level: Some(risk.clone()),
                            timestamp: elapsed,
                        });
                        if needs_approval && !always_approved.contains(&name) {
                            pending_approval = Some(PendingApproval {
                                tool_name: name,
                                tool_params: params,
                                risk_level: risk,
                            });
                        }
                    }
                    SimEvent::ToolResult(content) => {
                        messages.push(Message {
                            id: make_id(),
                            msg_type: MessageType::FunctionReturn,
                            content,
                            tool_name: None,
                            tool_params: None,
                            memory_action: None,
                            risk_level: None,
                            timestamp: elapsed,
                        });
                    }
                    SimEvent::Response(text) => {
                        streaming_is_thinking = false;
                        streaming_text = text;
                    }
                    SimEvent::Complete => {
                        if !streaming_text.is_empty() {
                            if streaming_is_thinking {
                                messages.push(Message {
                                    id: make_id(),
                                    msg_type: MessageType::Thinking,
                                    content: streaming_text.clone(),
                                    tool_name: None,
                                    tool_params: None,
                                    memory_action: None,
                                    risk_level: None,
                                    timestamp: elapsed,
                                });
                            } else {
                                messages.push(Message {
                                    id: make_id(),
                                    msg_type: MessageType::Assistant,
                                    content: streaming_text.clone(),
                                    tool_name: None,
                                    tool_params: None,
                                    memory_action: None,
                                    risk_level: None,
                                    timestamp: elapsed,
                                });
                            }
                            streaming_text.clear();
                        }
                        is_streaming = false;
                        status_text = "● ready".into();
                    }
                }
            }
        }

        // ── Build output lines ──────────────────────────────────────────
        let mut lines: Vec<String> = Vec::new();

        match phase {
            0 => {
                logo_frame = ((elapsed / 150) % 8) as usize;
                let countdown = 3u64.saturating_sub(elapsed / 1000);
                let pad_top = height.saturating_sub(10) / 2;
                for _ in 0..pad_top {
                    lines.push(String::new());
                }
                for row in LOGO_FRAMES[logo_frame] {
                    lines.push(format!("{}{}{}", fg(theme.arc), row, RESET));
                }
                lines.push(String::new());
                lines.push(format!(
                    "{}{}storm{} {}{} · API key auth{}",
                    BOLD,
                    fg(theme.text),
                    RESET,
                    fg(theme.dim),
                    model,
                    RESET
                ));
                lines.push(format!(
                    "{}{}{}",
                    fg(theme.dim),
                    std::env::current_dir().unwrap_or_default().display(),
                    RESET
                ));
                if countdown > 0 {
                    lines.push(format!(
                        "{}Starting in {}...{}",
                        fg(theme.dim),
                        countdown,
                        RESET
                    ));
                }
            }
            1 => {
                // Header bar
                let status_color = if is_streaming {
                    theme.arc
                } else {
                    theme.success
                };
                lines.push(format!(
                    "{}{}◆ storm{} {} · {}{}{}{}{}",
                    BOLD,
                    fg(theme.arc),
                    RESET,
                    fg(theme.dim),
                    model,
                    RESET,
                    fg(theme.dim),
                    " ",
                    RESET
                ));
                // Header status line
                lines.push(format!(
                    "{}{}{}{}{}{}",
                    fg(theme.dim),
                    "─".repeat(width.saturating_sub(20)),
                    "  ",
                    fg(status_color),
                    &status_text,
                    RESET
                ));

                // Messages
                let msg_area_height = height.saturating_sub(6);
                let mut msg_lines: Vec<String> = Vec::new();

                for msg in &messages {
                    match msg.msg_type {
                        MessageType::User => {
                            for line in word_wrap(&msg.content, width.saturating_sub(4)) {
                                msg_lines.push(format!(
                                    "{}{}{}▸ {}{}{}{}",
                                    bg(theme.user_bg),
                                    fg(theme.dim),
                                    fg(theme.user_text),
                                    &line,
                                    RESET,
                                    RESET,
                                    RESET
                                ));
                            }
                        }
                        MessageType::Assistant => {
                            for line in word_wrap(&msg.content, width.saturating_sub(4)) {
                                msg_lines.push(format!(
                                    "{}◆ {}{}{}",
                                    fg(theme.arc),
                                    fg(theme.text),
                                    &line,
                                    RESET
                                ));
                            }
                        }
                        MessageType::Thinking => {
                            msg_lines.push(format!(
                                "{}⟡ {}{}Reasoning{}",
                                fg(theme.dim),
                                DIM,
                                ITALIC,
                                RESET
                            ));
                            for line in word_wrap(&msg.content, width.saturating_sub(6)) {
                                msg_lines.push(format!(
                                    "  {}{}{}{}",
                                    DIM,
                                    fg(theme.dim),
                                    &line,
                                    RESET
                                ));
                            }
                        }
                        MessageType::FunctionCall => {
                            let (verb, target) = format_tool_verb(
                                msg.tool_name.as_deref().unwrap_or("tool"),
                                msg.tool_params.as_deref().unwrap_or(""),
                            );
                            let risk_color = match msg.risk_level.as_deref().unwrap_or("low") {
                                "high" => theme.error,
                                "medium" => theme.warning,
                                _ => theme.success,
                            };
                            msg_lines.push(format!(
                                "{}●{} {}{}▸ {}{}{} {}{}[{}]{}{}",
                                fg(risk_color),
                                fg(theme.arc),
                                BOLD,
                                fg(theme.arc),
                                &verb,
                                RESET,
                                fg(theme.text),
                                &target,
                                fg(risk_color),
                                msg.risk_level.as_deref().unwrap_or("low"),
                                RESET,
                                RESET
                            ));
                        }
                        MessageType::FunctionReturn => {
                            let is_error = msg.content.to_lowercase().contains("error")
                                || msg.content.to_lowercase().contains("denied")
                                || msg.content.to_lowercase().contains("fail");
                            let label_color = if is_error { theme.error } else { theme.success };
                            let label = if is_error { "Failed" } else { "Done" };
                            msg_lines.push(format!(
                                "{}●{} {}{}{}",
                                fg(label_color),
                                fg(label_color),
                                BOLD,
                                label,
                                RESET
                            ));
                            // Check for diff content
                            let has_diff = msg.content.contains("@@")
                                || msg.content.contains("\n-")
                                || msg.content.contains("\n+");
                            if has_diff {
                                for line in msg.content.lines() {
                                    msg_lines.push(format!("  {}", render_diff_line(line, theme)));
                                }
                            } else {
                                for line in msg.content.lines() {
                                    let is_code_block = line.starts_with("```");
                                    if is_code_block {
                                        msg_lines.push(format!(
                                            "  {}{}{}",
                                            fg(theme.dim),
                                            line,
                                            RESET
                                        ));
                                    } else {
                                        msg_lines.push(format!(
                                            "  {}{}{}",
                                            fg(theme.dim),
                                            line,
                                            RESET
                                        ));
                                    }
                                }
                            }
                        }
                        MessageType::MemoryOp => {
                            msg_lines.push(format!(
                                "{}◆{} {}{}{}: {}{}{}",
                                DIM,
                                RESET,
                                BOLD,
                                fg(theme.arc),
                                msg.memory_action.as_deref().unwrap_or("memory_op"),
                                fg(theme.dim),
                                &msg.content,
                                RESET
                            ));
                        }
                        MessageType::System => {
                            msg_lines.push(format!(
                                "{}│{}{} {}{}",
                                DIM,
                                fg(theme.dim),
                                &msg.content,
                                RESET,
                                RESET
                            ));
                        }
                    }
                    msg_lines.push(String::new());
                }

                // Streaming indicators
                if is_streaming && !streaming_text.is_empty() {
                    if streaming_is_thinking {
                        msg_lines.push(format!("{}⟡ Reasoning...{}", DIM, RESET));
                        for line in word_wrap(&streaming_text, width.saturating_sub(6)) {
                            msg_lines.push(format!("  {}{}{}{}", DIM, fg(theme.dim), &line, RESET));
                        }
                    } else {
                        for line in word_wrap(&streaming_text, width.saturating_sub(4)) {
                            msg_lines.push(format!(
                                "{}◆ {}{}{}",
                                fg(theme.arc),
                                fg(theme.text),
                                &line,
                                RESET
                            ));
                        }
                    }
                } else if is_streaming && streaming_text.is_empty() {
                    msg_lines.push(format!("{}⟡ Thinking...{}", DIM, RESET));
                }

                // Scroll logic
                let total = msg_lines.len();
                if scroll_offset + msg_area_height > total {
                    scroll_offset = total.saturating_sub(msg_area_height);
                }

                let visible_start = scroll_offset;
                let visible_end = std::cmp::min(visible_start + msg_area_height, total);
                for i in visible_start..visible_end {
                    lines.push(msg_lines[i].clone());
                }

                // Fill remaining space
                while lines.len() < height.saturating_sub(5) {
                    lines.push(String::new());
                }

                // Tool approval
                if let Some(ref approval) = pending_approval {
                    let (verb, target) =
                        format_tool_verb(&approval.tool_name, &approval.tool_params);
                    let risk_color = match approval.risk_level.as_str() {
                        "high" => theme.error,
                        "medium" => theme.warning,
                        _ => theme.success,
                    };
                    lines.push(format!(
                        "  Allow {}{}{} {}{} {}? {}[{}]{}",
                        BOLD,
                        fg(theme.arc),
                        &verb,
                        RESET,
                        fg(theme.text),
                        &target,
                        fg(risk_color),
                        &approval.risk_level,
                        RESET
                    ));
                    lines.push(format!(
                        "  {}[y]{}{} yes  {}[n]{}{} no  {}[a]{}{} always",
                        BOLD,
                        fg(theme.success),
                        RESET,
                        BOLD,
                        fg(theme.error),
                        RESET,
                        BOLD,
                        fg(theme.arc),
                        RESET
                    ));
                }

                // Command palette
                if show_commands {
                    let filtered = filter_commands(&input_buf);
                    lines.push(format!("{}{}─{} Commands:", fg(theme.arc), BOLD, RESET));
                    for cmd in filtered.iter().take(8) {
                        lines.push(format!(
                            "  {}{}{} {}{}",
                            fg(theme.arc),
                            cmd.name,
                            RESET,
                            fg(theme.dim),
                            cmd.description
                        ));
                    }
                }

                // Bottom divider
                lines.push(format!("{}{}{}", fg(theme.dim), "─".repeat(width), RESET));

                // Input bar
                let prompt = if is_streaming {
                    format!("{}●{} ", fg(theme.dim), RESET)
                } else {
                    format!("{}›{} ", fg(theme.dim), RESET)
                };
                let placeholder = if is_streaming {
                    "Storm is responding..."
                } else if pending_approval.is_some() {
                    "Waiting for approval..."
                } else {
                    "Enter your message..."
                };
                let display_input = if input_buf.is_empty() && !is_streaming {
                    format!("{}{}{}", DIM, placeholder, RESET)
                } else {
                    format!("{}{}{}", fg(theme.text), &input_buf, RESET)
                };
                lines.push(format!(
                    "{}{}{}",
                    prompt,
                    display_input,
                    if input_buf.is_empty() && !is_streaming {
                        String::new()
                    } else {
                        format!("{}█{}", DIM, RESET)
                    }
                ));

                // Footer
                lines.push(format!(
                    "{}{}/ for commands{} {}{}{} · $0.44 · 9.7% · {}{}",
                    fg(theme.dim),
                    RESET,
                    fg(theme.dim),
                    model,
                    RESET,
                    fg(theme.dim),
                    theme.name,
                    RESET
                ));
            }
            _ => {}
        }

        // ── Render ─────────────────────────────────────────────────────
        write!(stdout, "\x1b[H\x1b[J")?;
        for (i, line) in lines.iter().enumerate().take(height) {
            write!(stdout, "\x1b[{};1H{}", i + 1, line)?;
        }
        stdout.flush()?;

        // ── Input ──────────────────────────────────────────────────────
        if crossterm::event::poll(Duration::from_millis(50))? {
            if let Event::Key(key) = crossterm::event::read()? {
                match key.code {
                    KeyCode::Char('c') if key.modifiers.contains(KeyModifiers::CONTROL) => break,
                    KeyCode::Char('q') if phase == 0 => break,
                    KeyCode::Char('t') if key.modifiers.contains(KeyModifiers::CONTROL) => {
                        theme_idx = (theme_idx + 1) % themes.len();
                    }
                    KeyCode::Char('l') if key.modifiers.contains(KeyModifiers::CONTROL) => {
                        messages.clear();
                        messages.push(Message {
                            id: make_id(),
                            msg_type: MessageType::System,
                            content: "Screen cleared.".into(),
                            tool_name: None,
                            tool_params: None,
                            memory_action: None,
                            risk_level: None,
                            timestamp: 0,
                        });
                    }
                    KeyCode::Char('y') if pending_approval.is_some() => {
                        if let Some(_) = pending_approval.take() {
                            // approved - simulator continues
                        }
                    }
                    KeyCode::Char('n') if pending_approval.is_some() => {
                        if let Some(_) = pending_approval.take() {
                            messages.push(Message {
                                id: make_id(),
                                msg_type: MessageType::FunctionReturn,
                                content: "[Tool call denied by user]".into(),
                                tool_name: None,
                                tool_params: None,
                                memory_action: None,
                                risk_level: None,
                                timestamp: start.elapsed().as_millis() as u64,
                            });
                        }
                    }
                    KeyCode::Char('a') if pending_approval.is_some() => {
                        if let Some(approval) = pending_approval.take() {
                            always_approved.push(approval.tool_name);
                        }
                    }
                    KeyCode::Enter if phase == 1 && !is_streaming => {
                        let text = input_buf.trim().to_string();
                        if text.is_empty() {
                            continue;
                        }

                        show_commands = false;

                        // Slash command
                        if text.starts_with('/') {
                            if text == "/exit" {
                                break;
                            }
                            if text == "/clear" {
                                input_buf.clear();
                                messages.clear();
                                messages.push(Message {
                                    id: make_id(),
                                    msg_type: MessageType::System,
                                    content: "Screen cleared.".into(),
                                    tool_name: None,
                                    tool_params: None,
                                    memory_action: None,
                                    risk_level: None,
                                    timestamp: 0,
                                });
                                continue;
                            }
                            let result = execute_slash_command(&text);
                            messages.push(Message {
                                id: make_id(),
                                msg_type: MessageType::System,
                                content: result,
                                tool_name: None,
                                tool_params: None,
                                memory_action: None,
                                risk_level: None,
                                timestamp: start.elapsed().as_millis() as u64,
                            });
                            input_buf.clear();
                            continue;
                        }

                        // User message
                        messages.push(Message {
                            id: make_id(),
                            msg_type: MessageType::User,
                            content: text.clone(),
                            tool_name: None,
                            tool_params: None,
                            memory_action: None,
                            risk_level: None,
                            timestamp: start.elapsed().as_millis() as u64,
                        });

                        // Start simulation
                        is_streaming = true;
                        streaming_text.clear();
                        streaming_is_thinking = true;
                        scroll_offset = usize::MAX; // auto-scroll to bottom
                        sim = Some(Simulator::start(text, templates.clone()));
                        input_buf.clear();
                    }
                    KeyCode::Char(c)
                        if phase == 1 && pending_approval.is_none() && !is_streaming =>
                    {
                        input_buf.push(c);
                        show_commands = input_buf.starts_with('/');
                    }
                    KeyCode::Backspace if phase == 1 => {
                        input_buf.pop();
                        show_commands = input_buf.starts_with('/');
                    }
                    KeyCode::Up if phase == 1 => {
                        scroll_offset = scroll_offset.saturating_sub(3);
                    }
                    KeyCode::Down if phase == 1 => {
                        scroll_offset = scroll_offset.saturating_add(3);
                    }
                    KeyCode::PageUp if phase == 1 => {
                        scroll_offset = scroll_offset.saturating_sub(height.saturating_sub(8));
                    }
                    KeyCode::PageDown if phase == 1 => {
                        scroll_offset = scroll_offset.saturating_add(height.saturating_sub(8));
                    }
                    _ => {}
                }
            }
        }
    }

    if let Some(mut s) = sim.take() {
        s.cancel();
    }
    execute!(stdout, LeaveAlternateScreen)?;
    disable_raw_mode()?;
    Ok(())
}
