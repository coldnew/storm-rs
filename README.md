# storm-rs

**Compositor-based terminal UI framework. Ported to Rust. Fast. Layered. Unstoppable.**

A Rust port of the [Storm](https://github.com/orchetron/storm) TUI framework. Storm treats your terminal like a **display server** — cell-level diffing, dual-speed rendering, and typed-array buffers. storm-rs brings the same architecture to Rust with a native `jsx!` macro.

## Quick start

```bash
cargo add storm-rs
```

```rust
use storm_rs::{jsx, render, use_input, use_tui, Box, Spinner, Text};

fn app() -> RsxNode {
    let tui = use_tui();
    let exit = tui.exit.clone();

    use_input(move |e| {
        if e.key == "c" && e.ctrl { exit(); }
    });

    jsx! {
        <Box padding={1}>
            <Spinner type="diamond" color="#82AAFF" />
            <Text bold color="#82AAFF">"storm is alive"</Text>
        </Box>
    }
}

fn main() {
    render(app()).wait_until_exit();
}
```

## Build an AI agent terminal

```rust
use storm_rs::{jsx, render, Box, MessageBubble, OperationTree,
               ApprovalPrompt, use_terminal, use_tui, use_input};

fn app() -> RsxNode {
    let { width, height } = use_terminal();
    let tui = use_tui();
    let exit = tui.exit.clone();

    use_input(move |e| {
        if e.key == "c" && e.ctrl { exit(); }
    });

    jsx! {
        <Box flexDirection="column" width={width} height={height}>
            <MessageBubble role="assistant">"I'll fix the bug in auth.ts."</MessageBubble>
            <OperationTree nodes={[
                { id: "1", label: "Reading auth.ts", status: "completed", durationMs: 120 },
                { id: "2", label: "Editing code", status: "running" },
                { id: "3", label: "Running tests", status: "pending" },
            ]} />
            <ApprovalPrompt tool="writeFile" risk="medium"
                params={{"path": "auth.ts"}} onSelect={|| {}} />
        </Box>
    }
}

fn main() {
    render(app()).wait_until_exit();
}
```

## How it renders

Every frame flows through: **RSX → Layout → Buffer → Diff → TTY**. Animation frames skip RSX and Layout — buffer to terminal in sub-millisecond. Cell-level diffing means only mutated cells are emitted; on a typical scroll frame **97% are skipped**.

## Features

- **Cell-level diffing** with minimal ANSI output
- **Double-buffered screen rendering** with damage tracking
- **Full Unicode support** with terminal width detection
- **Theme system** with 12 built-in presets + live hot-reload
- **Flexbox layout engine** with grid support
- **Input handling** — keyboard, mouse, paste, focus management
- **Plugin system** — vim mode, compact mode, auto-scroll, screenshot, status bar
- **DevTools** — profiler, inspector, render heatmap, accessibility audit, time-travel
- **SSH** — serve your app over SSH with built-in auth
- **JSX-like syntax** via the `jsx!` macro
- **i18n** — locales, RTL, pluralization
- **Animations** — spring physics, transitions, easing functions

## What's inside

| Category | Count | Highlights |
|----------|-------|------------|
| **Components** | 90+ | Box, Text, Spinner (14 types), ScrollView, Tabs, Modal, Table, DataGrid, Tree, Form, Select, CommandPalette, Markdown, DatePicker, DiffView, and more |
| **AI Widgets** | 15 | OperationTree, MessageBubble, ApprovalPrompt, StreamingText, SyntaxHighlight, TokenStream, ContextWindow, CostTracker |
| **Hooks** | 80+ | Focus, Input, Mouse, Animation, Scroll, Search, Async, Clipboard, History, Hotkey, Notification, Timer, and more |
| **Themes** | 12 | Arctic, Midnight, Ember, Voltage, Neon, High Contrast + `.storm.css` hot-reload |
| **DevTools** | 4 | Render heatmap, Accessibility audit, Time-travel, Inspector |

## Run examples

```bash
cargo run --example hello_world           # Basic JSX demo
cargo run --example storm_website         # Interactive cinematic demo
cargo run --example components_demo       # Component showcase
cargo run --example widgets_demo          # AI/widget demos
cargo run --example theme_demo            # Theme system demo
cargo run --example input_demo            # Input handling
cargo run --example readme_quickstart     # Quickstart example
cargo run --example readme_agent          # AI agent example
cargo run --example devtools_demo         # DevTools showcase
cargo run --example storm_code            # AI coding agent
cargo run --example storm_ops             # Operations dashboard
cargo run --example storm_agent           # Agent terminal
cargo run --example ssh_demo              # SSH remote terminal
cargo run --example parity_showcase_primitives  # Primitives showcase
cargo run --example parity_showcase_input       # Input showcase
cargo run --example parity_showcase_data        # Data display showcase
```

## Module overview

| Module | Description |
|--------|-------------|
| [`core`] | ScreenBuffer, DiffRenderer, ANSI encoding, terminal detection |
| [`input`] | Keyboard, mouse, paste event parsing |
| [`layout`] | Flexbox and grid layout computation |
| [`reconciler`] | Render pipeline, frame scheduling, paint |
| [`theme`] | Theme system with presets and color utilities |
| [`styles`] | Style system for text, layout, container properties |
| [`hooks`] | State, animation, focus, input, search, and more |
| [`rsx`] | Declarative JSX/RSX macro and node tree |
| [`components`] | All UI components |
| [`widgets`] | AI and dev widgets |
| [`plugins`] | Plugin system for extending functionality |
| [`devtools`] | Profiler, inspector, heatmap, time-travel |
| [`ssh`] | SSH client and server support |
| [`testing`] | Mock input, render output, snapshots |

## License

MIT — same as [Storm](https://github.com/orchetron/storm).
