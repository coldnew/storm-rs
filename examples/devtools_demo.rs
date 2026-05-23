//! DevTools Demo — Storm TUI with DevTools enabled.
//!
//! Press 1/2/3/4 to toggle each DevTools feature.
//! The app keeps running underneath — all overlays are non-blocking.
//!
//! 1 — Render Diff Heatmap
//! 2 — WCAG Accessibility Audit
//! 3 — Time-Travel (←→ scrub, 3/Esc exit)
//! 4 — DevTools Overlay ([] panels, jk navigate, space toggle)
//!
//! Ctrl+C to exit
//!
//! Usage: cargo run --example devtools_demo

use storm_rs::{
    enable_devTools, jsx, render, use_cleanup, use_input, use_interval, use_state, use_tui, Box,
    Spinner, Text,
};

fn clock() -> RsxNode {
    let tui = use_tui();
    let request_render = tui.request_render.clone();
    let time = use_state(|| chrono::Local::now().format("%H:%M:%S").to_string());

    use_interval(1000, || {
        let new_time = chrono::Local::now().format("%H:%M:%S").to_string();
        if *time.get() != new_time {
            time.set(new_time);
            request_render();
        }
    });

    jsx! {
        <Text color="#82AAFF" bold>{time.get()}</Text>
    }
}

fn counter() -> RsxNode {
    let count = use_state(|| 0);

    use_interval(2000, || {
        count.set(*count.get() + 1);
    });

    jsx! {
        <Box flexDirection="row" gap={1}>
            <Text dim>"Counter:"</Text>
            <Text color="#FFB800" bold>{count.get().to_string()}</Text>
        </Box>
    }
}

fn panel(title: &str, children: Vec<RsxNode>) -> RsxNode {
    jsx! {
        <Box flexDirection="column" borderStyle="single" borderColor="#333333" paddingX={1}>
            <Text bold color="#82AAFF">{title}</Text>
            {children}
        </Box>
    }
}

fn app() -> RsxNode {
    let tui = use_tui();
    let exit = tui.exit.clone();

    use_input(move |e| {
        if e.key == "c" && e.ctrl {
            exit();
        }
    });

    jsx! {
        <Box flexDirection="column" padding={1}>
            <Text bold color="#82AAFF">" Storm TUI DevTools Demo"</Text>
            <Text dim>" Press 1-4 to toggle features. App keeps running underneath.\n"</Text>

            <Box flexDirection="row" gap={1}>
                {panel("Live Clock", vec![clock()])}
                {panel("Spinner", vec![
                    jsx! {
                        <Box flexDirection="row" gap={1}>
                            <Spinner type="dots" />
                            <Text>"Processing..."</Text>
                        </Box>
                    }
                ])}
                {panel("Counter", vec![counter()])}
            </Box>

            <Box marginTop={1}>
                {panel("Static Content (stays cool on heatmap)", vec![
                    jsx! { <Text>"This text never changes. On the heatmap it fades to blue."</Text> },
                    jsx! { <Text>"Only spinner, clock, and counter should glow hot."</Text> }
                ])}
            </Box>

            <Box marginTop={1}>
                {panel("Contrast Test", vec![
                    jsx! { <Text color="#333333">"Dark gray on black — should FAIL a11y audit"</Text> },
                    jsx! { <Text color="#FFFFFF">"White on black — should PASS"</Text> },
                    jsx! { <Text color="#82AAFF" bold>"Brand blue on black — check the ratio"</Text> }
                ])}
            </Box>

            <Box marginTop={1} paddingX={1}>
                <Text dim color="#555555">
                    "1:Heatmap 2:A11y 3:Time-Travel(←→) 4:DevTools([]:panels jk:nav space:toggle) Ctrl+C:exit"
                </Text>
            </Box>
        </Box>
    }
}

fn main() {
    let app_handle = render(app());
    enable_dev_tools(app_handle);
    app_handle.wait_until_exit();
}
