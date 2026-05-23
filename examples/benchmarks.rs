//! Storm-rs Benchmark Suite
//!
//! Rust port of the Storm TypeScript benchmark suite.
//! Measures core operations: ScreenBuffer, char_width, DiffRenderer, Layout Engine.
//!
//! Run: cargo run --example benchmarks

use std::time::Instant;

use storm_rs::core::buffer::ScreenBuffer;
use storm_rs::core::diff::{DiffRenderer, LinkRange};
use storm_rs::core::types::{Attr, DEFAULT_COLOR};
use storm_rs::core::unicode::char_width;
use storm_rs::layout::engine::{
    compute_layout, Display, FlexDirection, GridTrack, LayoutNode, LayoutProps,
};

const W: usize = 120;
const H: usize = 40;
const ITERS: usize = 1000;

fn bench<F>(label: &str, iters: usize, f: F) -> f64
where
    F: FnMut(),
{
    let start = Instant::now();
    let mut f = f;
    for _ in 0..iters {
        f();
    }
    let elapsed = start.elapsed().as_secs_f64();
    let per_op_us = (elapsed / iters as f64) * 1_000_000.0;
    println!(
        "  {:<40} {:>8.2} µs/op  ({:>6} ops in {:.3}s)",
        label, per_op_us, iters, elapsed
    );
    per_op_us
}

fn section(title: &str) {
    println!("\n{}", "═".repeat(60));
    println!("  {}", title);
    println!("{}", "═".repeat(60));
}

fn main() {
    println!("storm-rs Benchmark Suite");
    println!("Buffer size: {}x{}, iterations: {}", W, H, ITERS);

    bench_buffer_operations();
    bench_char_width_lookup();
    bench_diff_renderer();
    bench_layout_engine();
    bench_full_frame();
}

fn bench_buffer_operations() {
    section("1. Buffer Operations");

    bench("ScreenBuffer::new", ITERS, || {
        let _buf = ScreenBuffer::new(W, H);
    });

    let buf = ScreenBuffer::new(W, H);
    bench("ScreenBuffer::clone", ITERS, || {
        let _ = buf.clone();
    });

    let mut buf = ScreenBuffer::new(W, H);
    bench("ScreenBuffer::write_string (full row)", ITERS, || {
        buf.write_string(
            0,
            0,
            "Hello, storm-rs benchmarks! Writing some text across the buffer.",
            0,
            0,
            Attr::NONE,
            W,
            DEFAULT_COLOR,
        );
    });

    bench("ScreenBuffer::clear", ITERS, || {
        buf.clear();
    });

    bench("ScreenBuffer::fill (full)", ITERS, || {
        buf.fill(0, 0, W, H, 'X', 0, 0, Attr::NONE, DEFAULT_COLOR);
    });

    let mut buf_a = ScreenBuffer::new(W, H);
    let buf_b = ScreenBuffer::new(W, H);
    bench("ScreenBuffer::copy_from", ITERS, || {
        buf_a.copy_from(&buf_b);
    });

    let mut buf_a = ScreenBuffer::new(W, H);
    let buf_b = ScreenBuffer::new(W, H);
    bench("ScreenBuffer::copy_painted_rows_from", ITERS, || {
        buf_a.copy_painted_rows_from(&buf_b);
    });
}

fn bench_char_width_lookup() {
    section("2. charWidth Lookup");

    let ascii_chars: Vec<char> = (0x20u8..=0x7e).map(|b| b as char).collect();
    let wide_chars: Vec<char> = vec!['中', '文', '字', '幅', '漢', '字', '韓', '国'];
    let combining_chars: Vec<char> = vec!['\u{0300}', '\u{0301}', '\u{0302}', '\u{0303}'];
    let emoji_chars: Vec<char> = vec!['😀', '🎉', '🚀', '✨'];

    let mut mixed: Vec<char> = Vec::new();
    mixed.extend_from_slice(&ascii_chars);
    mixed.extend_from_slice(&wide_chars);
    mixed.extend_from_slice(&combining_chars);
    mixed.extend_from_slice(&emoji_chars);

    let iters = 100_000;

    bench("char_width (ASCII)", iters, || {
        for &ch in &ascii_chars {
            std::hint::black_box(char_width(ch));
        }
    });

    bench("char_width (CJK wide)", iters, || {
        for &ch in &wide_chars {
            std::hint::black_box(char_width(ch));
        }
    });

    bench("char_width (combining)", iters, || {
        for &ch in &combining_chars {
            std::hint::black_box(char_width(ch));
        }
    });

    bench("char_width (emoji)", iters, || {
        for &ch in &emoji_chars {
            std::hint::black_box(char_width(ch));
        }
    });

    bench("char_width (mixed)", iters, || {
        for &ch in &mixed {
            std::hint::black_box(char_width(ch));
        }
    });
}

fn bench_diff_renderer() {
    section("3. Diff Renderer");

    let iters = 500;

    let mut renderer = DiffRenderer::new(W, H);
    let mut buf = ScreenBuffer::new(W, H);
    for y in 0..H {
        buf.write_string(
            0,
            y as isize,
            &format!("Line {:03} - initial content for diff benchmark", y),
            0,
            0,
            Attr::NONE,
            W,
            DEFAULT_COLOR,
        );
    }

    bench("DiffRenderer::render (initial frame)", iters, || {
        let result = renderer.render(&buf, &[], None);
        std::hint::black_box(&result);
    });

    let result = renderer.render(&buf, &[], None);
    std::hint::black_box(&result);

    bench("DiffRenderer::render (identical frame)", iters, || {
        let result = renderer.render(&buf, &[], None);
        std::hint::black_box(&result);
    });

    let mut buf_changed = buf.clone();
    for y in 0..5 {
        buf_changed.write_string(
            0,
            y as isize,
            &format!("CHANGED {:03} - modified row for diff test", y),
            196,
            0,
            Attr::NONE,
            W,
            DEFAULT_COLOR,
        );
    }

    bench("DiffRenderer::render (5 changed rows)", iters, || {
        let result = renderer.render(&buf_changed, &[], None);
        std::hint::black_box(&result);
        renderer.render(&buf, &[], None);
    });

    let mut buf_full = ScreenBuffer::new(W, H);
    for y in 0..H {
        buf_full.write_string(
            0,
            y as isize,
            &format!("NEW {:03} - completely different content here", y),
            46,
            0,
            Attr::BOLD,
            W,
            DEFAULT_COLOR,
        );
    }

    let mut renderer2 = DiffRenderer::new(W, H);
    let _ = renderer2.render(&buf, &[], None);

    bench("DiffRenderer::render (full change)", iters, || {
        let result = renderer2.render(&buf_full, &[], None);
        std::hint::black_box(&result);
    });

    let mut renderer3 = DiffRenderer::new(W, H);
    let _ = renderer3.render(&buf, &[], None);
    let mut buf_links = buf.clone();
    buf_links.write_string(5, 0, "clickable link text", 33, 0, Attr::UNDERLINE, W, 99);
    let links = vec![LinkRange {
        x1: 5,
        x2: 24,
        y: 0,
        url: "https://example.com".to_string(),
    }];

    bench("DiffRenderer::render (with links)", iters, || {
        let result = renderer3.render(&buf_links, &links, None);
        std::hint::black_box(&result);
    });
}

fn bench_layout_engine() {
    section("4. Layout Engine");

    let iters = 10_000;

    let flat_node = LayoutNode::new(LayoutProps {
        width: Some(80.0),
        height: Some(24.0),
        flex_direction: FlexDirection::Column,
        ..Default::default()
    })
    .with_children(
        (0..10)
            .map(|i| {
                LayoutNode::new(LayoutProps {
                    height: Some(2.0),
                    ..Default::default()
                })
                .with_natural_size(20.0, 2.0)
            })
            .collect(),
    );

    bench("compute_layout (flat 10 children)", iters, || {
        let result = compute_layout(&flat_node, 80.0, 24.0);
        std::hint::black_box(&result);
    });

    let nested_node = LayoutNode::new(LayoutProps {
        width: Some(80.0),
        height: Some(24.0),
        flex_direction: FlexDirection::Column,
        ..Default::default()
    })
    .with_children(vec![
        LayoutNode::new(LayoutProps {
            flex_direction: FlexDirection::Row,
            flex_grow: 1.0,
            ..Default::default()
        })
        .with_children(vec![
            LayoutNode::new(LayoutProps {
                width: Some(20.0),
                flex_grow: 1.0,
                ..Default::default()
            })
            .with_natural_size(20.0, 10.0),
            LayoutNode::new(LayoutProps {
                flex_direction: FlexDirection::Column,
                flex_grow: 2.0,
                ..Default::default()
            })
            .with_children(
                (0..5)
                    .map(|_| {
                        LayoutNode::new(LayoutProps {
                            height: Some(3.0),
                            ..Default::default()
                        })
                        .with_natural_size(15.0, 3.0)
                    })
                    .collect(),
            ),
        ]),
        LayoutNode::new(LayoutProps {
            height: Some(5.0),
            ..Default::default()
        })
        .with_natural_size(80.0, 5.0),
    ]);

    bench("compute_layout (nested)", iters, || {
        let result = compute_layout(&nested_node, 80.0, 24.0);
        std::hint::black_box(&result);
    });

    let grid_node = LayoutNode::new(LayoutProps {
        display: Display::Grid,
        width: Some(80.0),
        height: Some(24.0),
        grid_template_columns: vec![GridTrack::Fraction(1.0); 4],
        grid_template_rows: vec![GridTrack::Fraction(1.0); 3],
        ..Default::default()
    })
    .with_children(
        (0..12)
            .map(|i| {
                LayoutNode::new(LayoutProps {
                    ..Default::default()
                })
                .with_natural_size(20.0, 8.0)
            })
            .collect(),
    );

    bench("compute_layout (grid 4x3)", iters, || {
        let result = compute_layout(&grid_node, 80.0, 24.0);
        std::hint::black_box(&result);
    });
}

fn bench_full_frame() {
    section("5. Full Frame (combined pipeline)");

    let iters = 200;

    bench("full frame: write + layout + diff + render", iters, || {
        let mut buf = ScreenBuffer::new(W, H);
        for y in 0..H {
            buf.write_string(
                0,
                y as isize,
                &format!("Row {:03} │ some text content │ varied data ── end", y),
                0,
                0,
                Attr::NONE,
                W,
                DEFAULT_COLOR,
            );
        }

        let node = LayoutNode::new(LayoutProps {
            width: Some(W as f32),
            height: Some(H as f32),
            flex_direction: FlexDirection::Column,
            ..Default::default()
        })
        .with_children(
            (0..4)
                .map(|i| {
                    LayoutNode::new(LayoutProps {
                        flex_grow: 1.0,
                        ..Default::default()
                    })
                    .with_natural_size(W as f32 / 4.0, H as f32 / 4.0)
                })
                .collect(),
        );

        let layout = compute_layout(&node, W as f32, H as f32);
        std::hint::black_box(&layout);

        let mut renderer = DiffRenderer::new(W, H);
        let result = renderer.render(&buf, &[], None);
        std::hint::black_box(&result);
    });

    let mut buf = ScreenBuffer::new(W, H);
    for y in 0..H {
        buf.write_string(
            0,
            y as isize,
            &format!("Row {:03} │ some text content │ varied data ── end", y),
            0,
            0,
            Attr::NONE,
            W,
            DEFAULT_COLOR,
        );
    }
    let mut renderer = DiffRenderer::new(W, H);
    let _ = renderer.render(&buf, &[], None);

    bench("full frame: incremental diff (no change)", iters, || {
        let result = renderer.render(&buf, &[], None);
        std::hint::black_box(&result);
    });

    let mut buf2 = buf.clone();
    for y in 0..3 {
        buf2.write_string(
            0,
            y as isize,
            &format!("MOD {:03} │ changed content │ updated ── end", y),
            196,
            0,
            Attr::BOLD,
            W,
            DEFAULT_COLOR,
        );
    }

    bench(
        "full frame: incremental diff (3 rows changed)",
        iters,
        || {
            let result = renderer.render(&buf2, &[], None);
            std::hint::black_box(&result);
            renderer.render(&buf, &[], None);
        },
    );
}
