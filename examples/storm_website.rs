//! Storm Website — Interactive cinematic terminal demo using storm-rs components

use storm_rs::core::terminal_detect::TerminalCapabilities;
use storm_rs::rsx::{render_rsx, RsxNode};

const C_BLUE: &str = "#82AAFF";
const C_CYAN: &str = "#50C8FF";
const C_GREEN: &str = "#50C878";
const C_AMBER: &str = "#FFCC00";
const C_ORANGE: &str = "#FF8800";
const C_RED: &str = "#FF4444";
const C_DIM: &str = "#565F89";
const C_WHITE: &str = "#E5E2E1";

const DIAMOND: [&str; 5] = ["   ██   ", "  ██ ██  ", "██ ◆◆ ██", "  ██ ██  ", "   ██   "];

const LOGO: [&str; 6] = [
    "███████╗████████╗ ██████╗ ██████╗ ███╗   ███╗",
    "██╔════╝╚══██╔══╝██╔═══██╗██╔══██╗████╗ ████║",
    "███████╗   ██║   ██║   ██║██████╔╝██╔████╔██║",
    "╚════██║   ██║   ██║   ██║██╔══██╗██║╚██╔╝██║",
    "███████║   ██║   ╚██████╔╝██║   ██║██║ ╚═╝ ██║",
    "╚══════╝   ╚═╝    ╚═════╝ ╚═╝   ╚═╝╚═╝     ╚═╝",
];

fn box_node() -> RsxNode {
    RsxNode::new("box")
}

fn text_node<T: std::fmt::Display>(content: T) -> RsxNode {
    RsxNode::new("text").with_text(&content.to_string())
}

fn footer(accent: &str) -> RsxNode {
    box_node()
        .set_prop_value("height", 1)
        .set_prop_value("flexShrink", 0)
        .set_prop_value("paddingX", 2)
        .set_prop_value("flexDirection", "row")
        .add_child(
            text_node("◆◆ storm")
                .set_prop("bold", "true")
                .set_prop("color", accent),
        )
        .add_child(box_node().set_prop_value("flex", 1))
        .add_child(text_node("q to exit").set_prop("color", C_DIM))
}

fn header(title: &str, accent: &str, right: Option<&str>) -> RsxNode {
    let mut node = box_node()
        .set_prop_value("height", 1)
        .set_prop_value("flexShrink", 0)
        .set_prop_value("paddingX", 2)
        .set_prop_value("flexDirection", "row")
        .add_child(
            text_node(title)
                .set_prop("bold", "true")
                .set_prop("color", accent),
        )
        .add_child(box_node().set_prop_value("flex", 1));

    if let Some(r) = right {
        node = node.add_child(text_node(r).set_prop("color", C_DIM));
    }
    node
}

fn line(width: usize, color: &str) -> RsxNode {
    box_node()
        .set_prop_value("height", 1)
        .set_prop_value("paddingX", 2)
        .add_child(text_node("─".repeat(width.saturating_sub(4))).set_prop("color", color))
}

fn phase_hero(width: usize, height: usize, _elapsed: f64) -> RsxNode {
    let mut tree = box_node()
        .set_prop_value("flexDirection", "column")
        .set_prop_value("width", width)
        .set_prop_value("height", height);

    tree = tree.add_child(box_node().set_prop_value("flex", 1));

    let mut diamond_box = box_node()
        .set_prop_value("flexDirection", "column")
        .set_prop_value("alignItems", "center")
        .set_prop_value("width", width);
    for line in &DIAMOND {
        diamond_box = diamond_box.add_child(
            text_node(*line)
                .set_prop("bold", "true")
                .set_prop("color", C_BLUE),
        );
    }
    tree = tree.add_child(diamond_box);
    tree = tree.add_child(box_node().set_prop_value("height", 1));

    let mut logo_box = box_node()
        .set_prop_value("flexDirection", "column")
        .set_prop_value("alignItems", "center")
        .set_prop_value("width", width);
    for line in &LOGO {
        logo_box = logo_box.add_child(
            text_node(*line)
                .set_prop("bold", "true")
                .set_prop("color", C_BLUE),
        );
    }
    tree = tree.add_child(logo_box);
    tree = tree.add_child(box_node().set_prop_value("height", 2));

    tree = tree.add_child(
        box_node()
            .set_prop_value("flexDirection", "row")
            .set_prop_value("justifyContent", "center")
            .set_prop_value("width", width)
            .add_child(
                text_node("Fast. Layered. Unstoppable.")
                    .set_prop("bold", "true")
                    .set_prop("color", C_WHITE),
            ),
    );
    tree = tree.add_child(box_node().set_prop_value("height", 1));
    tree = tree.add_child(
        box_node()
            .set_prop_value("flexDirection", "row")
            .set_prop_value("justifyContent", "center")
            .set_prop_value("width", width)
            .add_child(
                text_node("The high-performance rendering engine for terminal UIs")
                    .set_prop("color", C_DIM),
            ),
    );
    tree = tree.add_child(box_node().set_prop_value("height", 2));
    tree = tree.add_child(
        box_node()
            .set_prop_value("flexDirection", "row")
            .set_prop_value("justifyContent", "center")
            .set_prop_value("width", width)
            .set_prop_value("gap", 3)
            .add_child(text_node("97 components").set_prop("color", C_BLUE))
            .add_child(text_node("·").set_prop("color", C_DIM))
            .add_child(text_node("15 AI widgets").set_prop("color", C_CYAN))
            .add_child(text_node("·").set_prop("color", C_DIM))
            .add_child(text_node("83 hooks").set_prop("color", C_GREEN))
            .add_child(text_node("·").set_prop("color", C_DIM))
            .add_child(text_node("12 themes").set_prop("color", C_AMBER)),
    );

    tree = tree.add_child(box_node().set_prop_value("flex", 1));
    tree = tree.add_child(footer(C_BLUE));

    tree
}

fn phase_renderer(width: usize, height: usize, elapsed: f64) -> RsxNode {
    let pipe = ((elapsed / 1.0) as usize).min(4);
    let f_val = (elapsed / 3.0).min(1.0);
    let skip = (97.0 * f_val).round() as usize;
    let frame_ms = 0.5 * f_val;
    let comp = (92.0 * f_val).round() as usize;

    let grid_w = 40.min(width.saturating_sub(20));
    let grid_h = 4;

    let stages = [
        "React Tree",
        "Layout",
        "Cell Buffer",
        "Diff Engine",
        "Terminal",
    ];

    let mut tree = box_node()
        .set_prop_value("flexDirection", "column")
        .set_prop_value("width", width)
        .set_prop_value("height", height);

    tree = tree.add_child(header(
        "CELL-LEVEL RENDERING",
        C_ORANGE,
        Some(&format!("{}% cells skipped", skip)),
    ));
    tree = tree.add_child(line(width, C_ORANGE));

    let mut center_col = box_node()
        .set_prop_value("flex", 1)
        .set_prop_value("flexDirection", "column")
        .set_prop_value("justifyContent", "center")
        .set_prop_value("alignItems", "center");
    center_col = center_col.add_child(
        text_node("10,000 cells per frame. Only mutations are written.")
            .set_prop("bold", "true")
            .set_prop("color", C_DIM),
    );
    center_col = center_col.add_child(box_node().set_prop_value("height", 1));

    for y in 0..grid_h {
        let mut row = box_node()
            .set_prop_value("flexDirection", "row")
            .set_prop_value("justifyContent", "center");
        for x in 0..grid_w {
            let is_mut =
                ((elapsed * 2.0 + x as f64 * 0.3 + y as f64 * 0.7).sin() + 1.0) / 2.0 > 0.85;
            let color = if is_mut { C_RED } else { C_DIM };
            let content = if is_mut { "█" } else { "·" };
            let mut txt = text_node(content).set_prop("color", color);
            if is_mut {
                txt = txt.set_prop("bold", "true");
            }
            row = row.add_child(txt);
        }
        center_col = center_col.add_child(row);
    }

    center_col = center_col.add_child(box_node().set_prop_value("height", 1));
    center_col = center_col.add_child(
        box_node()
            .set_prop_value("flexDirection", "row")
            .set_prop_value("gap", 4)
            .add_child(text_node("· = skipped (97%)").set_prop("color", C_DIM))
            .add_child(text_node("█ = written (3%)").set_prop("color", C_RED)),
    );
    center_col = center_col.add_child(box_node().set_prop_value("height", 2));

    center_col = center_col.add_child(
        box_node()
            .set_prop_value("flexDirection", "row")
            .set_prop_value("gap", 4)
            .add_child(
                box_node()
                    .set_prop_value("flexDirection", "column")
                    .set_prop_value("alignItems", "center")
                    .add_child(
                        text_node(format!("{}%", skip))
                            .set_prop("bold", "true")
                            .set_prop("color", C_AMBER),
                    )
                    .add_child(text_node("skip rate").set_prop("color", C_DIM)),
            )
            .add_child(
                box_node()
                    .set_prop_value("flexDirection", "column")
                    .set_prop_value("alignItems", "center")
                    .add_child(
                        text_node(format!("<{:.1}ms", frame_ms))
                            .set_prop("bold", "true")
                            .set_prop("color", C_CYAN),
                    )
                    .add_child(text_node("frame time").set_prop("color", C_DIM)),
            )
            .add_child(
                box_node()
                    .set_prop_value("flexDirection", "column")
                    .set_prop_value("alignItems", "center")
                    .add_child(
                        text_node(format!("{}+", comp))
                            .set_prop("bold", "true")
                            .set_prop("color", C_GREEN),
                    )
                    .add_child(text_node("components").set_prop("color", C_DIM)),
            ),
    );

    center_col = center_col.add_child(box_node().set_prop_value("height", 2));

    let mut pipe_row = box_node()
        .set_prop_value("flexDirection", "row")
        .set_prop_value("alignItems", "center")
        .set_prop_value("justifyContent", "center");
    for (i, stage) in stages.iter().enumerate() {
        if i > 0 {
            let sep_color = if i <= pipe { C_CYAN } else { C_DIM };
            pipe_row = pipe_row.add_child(text_node(" → ").set_prop("color", sep_color));
        }
        let on = i <= pipe;
        let border_color = if on { C_CYAN } else { C_DIM };
        let text_color = if on { C_CYAN } else { C_DIM };
        pipe_row = pipe_row.add_child(
            box_node()
                .set_prop_value("borderStyle", "round")
                .set_prop_value("borderColor", border_color)
                .set_prop_value("paddingX", 1)
                .add_child(
                    text_node(*stage)
                        .set_prop_value("bold", on)
                        .set_prop("color", text_color),
                ),
        );
    }
    center_col = center_col.add_child(pipe_row);

    tree = tree.add_child(center_col);
    tree = tree.add_child(line(width, C_ORANGE));
    tree = tree.add_child(footer(C_ORANGE));

    tree
}

fn main() {
    let caps = TerminalCapabilities::default();
    let width = caps.columns;
    let height = caps.rows;

    if width == 0 || height == 0 {
        let tree = phase_hero(80, 24, 0.0);
        println!("{}", render_rsx(&tree, 80, 24));
        return;
    }

    let start = std::time::Instant::now();
    let frame_ms = 1000 / 30;

    let interactive = width > 0 && height > 0;

    loop {
        let elapsed = start.elapsed().as_secs_f64();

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

        let tree = match phase {
            1 => phase_hero(width, height, pe),
            2 => phase_renderer(width, height, pe),
            _ => phase_hero(width, height, pe),
        };

        let output = render_rsx(&tree, width, height);

        print!("{}", output);
        std::io::Write::flush(&mut std::io::stdout()).unwrap();

        std::thread::sleep(std::time::Duration::from_millis(frame_ms));

        if interactive {
            use crossterm::event::{poll, read, Event, KeyCode, KeyModifiers};
            match poll(std::time::Duration::from_millis(16)) {
                Ok(true) => {
                    if let Ok(Event::Key(key)) = read() {
                        if key.code == KeyCode::Char('q')
                            || (key.code == KeyCode::Char('c')
                                && key.modifiers.contains(KeyModifiers::CONTROL))
                        {
                            break;
                        }
                    }
                }
                Ok(false) => {}
                Err(_) => break,
            }
        } else {
            break;
        }
    }

    println!("{}", storm_rs::core::ansi::CURSOR_SHOW);
}
