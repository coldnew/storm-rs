//! Quickstart example — render "storm is alive" with a spinner animation.
//!
//! Usage: cargo run --example readme_quickstart

use storm_rs::{jsx, render, use_input, use_tui, Box, Spinner, Text};

fn app() -> RsxNode {
    let tui = use_tui();
    let exit = tui.exit.clone();

    use_input(move |e| {
        if e.key == "c" && e.ctrl {
            exit();
        }
    });

    jsx! {
        <Box padding={1}>
            <Spinner type="diamond" color="#82AAFF" />
            <Text bold color="#82AAFF">" storm is alive"</Text>
        </Box>
    }
}

fn main() {
    render(app()).wait_until_exit();
}
