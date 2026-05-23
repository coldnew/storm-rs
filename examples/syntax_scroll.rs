//! SyntaxHighlight scroll demo — 10,000 lines of TypeScript, scrollable.
//! Arrow keys, PgUp/PgDn, mouse wheel to scroll. Ctrl+C to quit.
//!
//! Usage: cargo run --example syntax_scroll

use storm_rs::{render, Box, Text, SyntaxHighlight, SyntaxLanguage, use_terminal, use_tui, use_input, jsx};

fn generate_code(lines: usize) -> String {
    let templates = [
        "const value_{i}: number = Math.floor(Math.random() * 1000);",
        "function process_{i}(input: string): boolean { return input.length > 0; }",
        "interface Config_{i} { name: string; enabled: boolean; timeout: number; }",
        "export class Handler_{i} extends BaseHandler { handle() { return true; } }",
        "// TODO: optimize this section for better performance",
        "const result = await fetch(`https://api.example.com/data/${i}`);",
        "if (value > threshold) { console.log(\"exceeded limit\"); counter++; }",
        "const items: Array<{ id: string; label: string }> = [];",
        "for (let j = 0; j < data.length; j++) { sum += data[j] ?? 0; }",
        "type EventMap_{i} = Record<string, (...args: unknown[]) => void>;",
    ];
    
    let mut out = Vec::with_capacity(lines);
    for i in 0..lines {
        let t = templates[i % templates.len()];
        out.push(t.replace("{i}", &i.to_string()));
    }
    out.join("\n")
}

fn app() -> RsxNode {
    let { width, height } = use_terminal();
    let tui = use_tui();
    let exit = tui.exit.clone();
    let code = generate_code(10_000);
    
    use_input(move |e| {
        if e.key == "c" && e.ctrl {
            exit();
        }
    });

    jsx! {
        <Box flexDirection="column" width={width} height={height}>
            <Box height={1} width={width}>
                <Text bold color="#82AAFF">" 10,000 lines of TypeScript "</Text>
                <Text dim>" — scroll with ↑↓ PgUp/PgDn mouse wheel — Ctrl+C to quit"</Text>
            </Box>
            <SyntaxHighlight code={code} language={SyntaxLanguage::TypeScript} width={width} height={height - 1} />
        </Box>
    }
}

fn main() {
    render(app()).wait_until_exit();
}
