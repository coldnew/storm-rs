//! Agent demo — MessageBubble, OperationTree, and ApprovalPrompt widgets.
//!
//! Usage: cargo run --example readme_agent

use storm_rs::{render, Box, MessageBubble, OperationTree, ApprovalPrompt, use_terminal, use_tui, use_input, jsx};

fn app() -> RsxNode {
    let { width, height } = use_terminal();
    let tui = use_tui();
    let exit = tui.exit.clone();
    
    use_input(move |e| {
        if e.key == "c" && e.ctrl {
            exit();
        }
    });

    jsx! {
        <Box flexDirection="column" width={width} height={height}>
            <MessageBubble role="assistant">"I'll fix the bug in auth.ts."</MessageBubble>

            <OperationTree nodes={[
                { id: "1", label: "Reading auth.ts", status: "completed", durationMs: 120 },
                { id: "2", label: "Editing code", status: "running" },
                { id: "3", label: "Running tests", status: "pending" },
            ]} />

            <ApprovalPrompt tool="writeFile" risk="medium" params={{"path": "auth.ts"}} onSelect={|| {}} />
        </Box>
    }
}

fn main() {
    render(app()).wait_until_exit();
}
