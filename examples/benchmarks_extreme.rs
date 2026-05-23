//! Storm-rs Extreme Performance Benchmark Suite
//!
//! Pushes every subsystem to its limits with 4K terminal buffers,
//! 1M char_width lookups, extreme diff scenarios, huge layout trees,
//! real FPS pipeline measurement, and memory stress tests.
//!
//! Run: cargo run --example benchmarks_extreme

use std::time::Instant;

use storm_rs::core::buffer::ScreenBuffer;
use storm_rs::core::diff::{DiffRenderer, LinkRange};
use storm_rs::core::types::{Attr, DEFAULT_COLOR};
use storm_rs::core::unicode::char_width;
use storm_rs::layout::engine::{
    compute_layout, Display, FlexDirection, GridTrack, LayoutNode, LayoutProps,
};

struct BenchResult {
    min: f64,
    max: f64,
    avg: f64,
    p50: f64,
    p99: f64,
    ops: f64,
}

fn bench(label: &str, iterations: usize, mut fn_to_bench: impl FnMut()) -> BenchResult {
    const WARMUP: usize = 50;
    for _ in 0..WARMUP {
        fn_to_bench();
    }

    let mut samples: Vec<f64> = Vec::with_capacity(iterations);
    for _ in 0..iterations {
        let start = Instant::now();
        fn_to_bench();
        let elapsed_ns = start.elapsed().as_nanos() as f64;
        samples.push(elapsed_ns / 1000.0);
    }

    samples.sort_by(|a, b| a.partial_cmp(b).unwrap());

    let min = samples[0];
    let max = samples[samples.len() - 1];
    let sum: f64 = samples.iter().sum();
    let avg = sum / samples.len() as f64;
    let p50 = samples[samples.len() * 50 / 100];
    let p99 = samples[samples.len() * 99 / 100];
    let ops = 1_000_000.0 / avg;

    println!(
        "  {:<50} {:>8.1} µs  p50={:>7.1}  p99={:>7.1}  ops={:>10.0}",
        label, avg, p50, p99, ops,
    );

    BenchResult {
        min,
        max,
        avg,
        p50,
        p99,
        ops,
    }
}

fn header(title: &str) {
    println!("\n\x1b[35m{}\x1b[0m", format!("══ {} ══", title),);
}

fn subheader(title: &str) {
    println!("\x1b[36m  ── {} ──\x1b[0m", title);
}

// ────────────────────────────────────────────────────────────────
// 1. Buffer — 4K Terminal (300x80 = 24,000 cells)
// ────────────────────────────────────────────────────────────────
fn bench_buffer_4k() {
    header("1. Buffer — 4K Terminal (300×80 = 24,000 cells)");
    let w = 300;
    let h = 80;
    let iters = 500;

    bench("ScreenBuffer::new (300×80)", iters, || {
        let _buf = ScreenBuffer::new(w, h);
    });

    let mut buf = ScreenBuffer::new(w, h);
    bench("fill (full 300×80)", iters, || {
        buf.fill(0, 0, w, h, 'X', 0, 0, Attr::NONE, DEFAULT_COLOR);
    });

    bench("clear (300×80)", iters, || {
        buf.clear();
    });

    let buf = ScreenBuffer::new(w, h);
    bench("clone (300×80)", iters, || {
        let _ = buf.clone();
    });
}

// ────────────────────────────────────────────────────────────────
// 2. Buffer — Mega (500x200 = 100,000 cells)
// ────────────────────────────────────────────────────────────────
fn bench_buffer_mega() {
    header("2. Buffer — Mega (500×200 = 100,000 cells)");
    let w = 500;
    let h = 200;
    let iters = 200;

    bench("ScreenBuffer::new (500×200)", iters, || {
        let _buf = ScreenBuffer::new(w, h);
    });

    let mut buf = ScreenBuffer::new(w, h);
    bench("fill (full 500×200)", iters, || {
        buf.fill(0, 0, w, h, 'M', 33, 0, Attr::BOLD, DEFAULT_COLOR);
    });

    bench("clear (500×200)", iters, || {
        buf.clear();
    });

    let buf = ScreenBuffer::new(w, h);
    bench("clone (500×200)", iters, || {
        let _ = buf.clone();
    });

    let mut buf_a = ScreenBuffer::new(w, h);
    let buf_b = ScreenBuffer::new(w, h);
    bench("copy_from (500×200)", iters, || {
        buf_a.copy_from(&buf_b);
    });

    bench("copy_painted_rows_from (500×200)", iters, || {
        buf_a.copy_painted_rows_from(&buf_b);
    });
}

// ────────────────────────────────────────────────────────────────
// 3. charWidth — 1 Million Characters
// ────────────────────────────────────────────────────────────────
fn bench_charwidth_1m() {
    header("3. charWidth — 1 Million Characters");

    let ascii_chars: Vec<char> = (0x20u8..=0x7e).map(|b| b as char).collect();
    let cjk_chars: Vec<char> = vec![
        '中', '文', '字', '幅', '漢', '字', '韓', '国', '日', '本', '語', '東', '京', '大', '学',
        '電', '車', '駅', '道', '路',
    ];
    let emoji_chars: Vec<char> = vec!['😀', '🎉', '🚀', '✨', '❤', '🔥', '💯', '⭐', '🎯', '🏆'];

    let mut mixed: Vec<char> = Vec::new();
    for _ in 0..5000 {
        mixed.extend_from_slice(&ascii_chars);
        mixed.push(cjk_chars[mixed.len() % cjk_chars.len()]);
        mixed.push(emoji_chars[mixed.len() % emoji_chars.len()]);
    }

    let ascii_1m: Vec<char> = (0..1_000_000)
        .map(|i| ascii_chars[i % ascii_chars.len()])
        .collect();
    let total_mixed = mixed.len();
    let iters = 10;

    subheader("Mixed ASCII/CJK/Emoji (~150K chars, 10 iters = ~1.5M calls)");
    bench("char_width (mixed 1M+)", iters, || {
        for &ch in &mixed {
            std::hint::black_box(char_width(ch));
        }
    });

    subheader("ASCII-only (1M chars, 10 iters = 10M calls)");
    bench("char_width (ASCII 1M×10)", iters, || {
        for &ch in &ascii_1m {
            std::hint::black_box(char_width(ch));
        }
    });

    subheader("CJK-only (10 iters over 20 chars)");
    let cjk_it = 50_000;
    bench("char_width (CJK)", cjk_it, || {
        for &ch in &cjk_chars {
            std::hint::black_box(char_width(ch));
        }
    });

    subheader("Emoji-only (10 iters over 10 chars)");
    let emoji_it = 100_000;
    bench("char_width (emoji)", emoji_it, || {
        for &ch in &emoji_chars {
            std::hint::black_box(char_width(ch));
        }
    });

    let _ = total_mixed;
}

// ────────────────────────────────────────────────────────────────
// 4. Diff — Extreme Scenarios (300x80)
// ────────────────────────────────────────────────────────────────
fn bench_diff_extreme() {
    header("4. Diff — Extreme Scenarios (300×80)");
    let w = 300;
    let h = 80;
    let iters = 100;

    let mut buf = ScreenBuffer::new(w, h);
    for y in 0..h {
        buf.write_string(
            0,
            y as isize,
            &format!(
                "{:0>4} │ baseline content for extreme diff benchmark ── end",
                y
            ),
            0,
            0,
            Attr::NONE,
            w,
            DEFAULT_COLOR,
        );
    }

    subheader("All cells change");
    let mut renderer = DiffRenderer::new(w, h);
    let _ = renderer.render(&buf, &[], None);

    let mut buf_full = ScreenBuffer::new(w, h);
    for y in 0..h {
        buf_full.write_string(
            0,
            y as isize,
            &format!(
                ">>> {:0>4} │ completely different content for full change <<<",
                y
            ),
            196,
            21,
            Attr::BOLD,
            w,
            DEFAULT_COLOR,
        );
    }

    bench("render (all cells change)", iters, || {
        let result = renderer.render(&buf_full, &[], None);
        std::hint::black_box(&result);
        renderer.render(&buf, &[], None);
    });

    subheader("Zero cells change (identical)");
    let mut renderer_same = DiffRenderer::new(w, h);
    let _ = renderer_same.render(&buf, &[], None);

    bench("render (zero cells change)", iters, || {
        let result = renderer_same.render(&buf, &[], None);
        std::hint::black_box(&result);
    });

    subheader("3 rows change");
    let mut renderer_3 = DiffRenderer::new(w, h);
    let _ = renderer_3.render(&buf, &[], None);

    let mut buf_3 = buf.clone();
    for y in 0..3usize {
        buf_3.write_string(
            0,
            y as isize,
            &format!("MOD {:0>4} │ only these rows changed ── end", y),
            196,
            0,
            Attr::BOLD,
            w,
            DEFAULT_COLOR,
        );
    }

    bench("render (3 rows change)", iters, || {
        let result = renderer_3.render(&buf_3, &[], None);
        std::hint::black_box(&result);
        renderer_3.render(&buf, &[], None);
    });
}

// ────────────────────────────────────────────────────────────────
// 5. Layout — Extreme Tree Sizes
// ────────────────────────────────────────────────────────────────
fn bench_layout_extreme() {
    header("5. Layout — Extreme Tree Sizes");

    subheader("5K flat children");
    let node_5k = LayoutNode::new(LayoutProps {
        width: Some(300.0),
        height: Some(80.0),
        flex_direction: FlexDirection::Column,
        ..Default::default()
    })
    .with_children(
        (0..5_000)
            .map(|_| {
                LayoutNode::new(LayoutProps {
                    height: Some(1.0),
                    ..Default::default()
                })
                .with_natural_size(300.0, 1.0)
            })
            .collect(),
    );

    bench("compute_layout (5K flat)", 50, || {
        let result = compute_layout(&node_5k, 300.0, 80.0);
        std::hint::black_box(&result);
    });

    subheader("10K flat children");
    let node_10k = LayoutNode::new(LayoutProps {
        width: Some(300.0),
        height: Some(80.0),
        flex_direction: FlexDirection::Column,
        ..Default::default()
    })
    .with_children(
        (0..10_000)
            .map(|_| {
                LayoutNode::new(LayoutProps {
                    height: Some(1.0),
                    ..Default::default()
                })
                .with_natural_size(300.0, 1.0)
            })
            .collect(),
    );

    bench("compute_layout (10K flat)", 10, || {
        let result = compute_layout(&node_10k, 300.0, 80.0);
        std::hint::black_box(&result);
    });

    subheader("50K flat children");
    let node_50k = LayoutNode::new(LayoutProps {
        width: Some(300.0),
        height: Some(80.0),
        flex_direction: FlexDirection::Column,
        ..Default::default()
    })
    .with_children(
        (0..50_000)
            .map(|_| {
                LayoutNode::new(LayoutProps {
                    height: Some(1.0),
                    ..Default::default()
                })
                .with_natural_size(300.0, 1.0)
            })
            .collect(),
    );

    bench("compute_layout (50K flat)", 3, || {
        let result = compute_layout(&node_50k, 300.0, 80.0);
        std::hint::black_box(&result);
    });

    subheader("50-level deep nesting");
    let mut deep_node = LayoutNode::new(LayoutProps {
        flex_direction: FlexDirection::Column,
        flex_grow: 1.0,
        ..Default::default()
    })
    .with_natural_size(300.0, 80.0);

    for _ in 0..50 {
        let inner = std::mem::replace(
            &mut deep_node,
            LayoutNode::new(LayoutProps {
                width: Some(300.0),
                height: Some(80.0),
                flex_direction: FlexDirection::Column,
                ..Default::default()
            }),
        );
        deep_node = LayoutNode::new(LayoutProps {
            flex_direction: FlexDirection::Column,
            flex_grow: 1.0,
            ..Default::default()
        })
        .with_children(vec![inner]);
    }

    bench("compute_layout (50-deep nest)", 100, || {
        let result = compute_layout(&deep_node, 300.0, 80.0);
        std::hint::black_box(&result);
    });

    subheader("Grid 20×20 (400 children)");
    let grid_node = LayoutNode::new(LayoutProps {
        display: Display::Grid,
        width: Some(300.0),
        height: Some(80.0),
        grid_template_columns: vec![GridTrack::Fraction(1.0); 20],
        grid_template_rows: vec![GridTrack::Fraction(1.0); 20],
        ..Default::default()
    })
    .with_children(
        (0..400)
            .map(|_| {
                LayoutNode::new(LayoutProps {
                    ..Default::default()
                })
                .with_natural_size(15.0, 4.0)
            })
            .collect(),
    );

    bench("compute_layout (grid 20×20)", 100, || {
        let result = compute_layout(&grid_node, 300.0, 80.0);
        std::hint::black_box(&result);
    });
}

// ────────────────────────────────────────────────────────────────
// 6. Real FPS — Full Render Pipeline
// ────────────────────────────────────────────────────────────────
fn bench_real_fps() {
    header("6. Real FPS — Full Render Pipeline");
    let w = 120;
    let h = 40;
    let iters = 200;

    let mut buf = ScreenBuffer::new(w, h);
    for y in 0..h {
        buf.write_string(
            0,
            y as isize,
            &format!("Row {:0>3} │ baseline frame content ── end", y),
            0,
            0,
            Attr::NONE,
            w,
            DEFAULT_COLOR,
        );
    }
    let mut renderer = DiffRenderer::new(w, h);
    let _ = renderer.render(&buf, &[], None);

    subheader("3 rows change per frame (typical UI update)");
    let mut buf_3 = buf.clone();
    let mut frame = 0u64;

    bench("full pipeline (3 rows/frame)", iters, || {
        for y in 0..3 {
            let row = ((frame + y as u64) % h as u64) as isize;
            buf_3.write_string(
                0,
                row,
                &format!("UPD {:0>3} │ incremental change ── end", row),
                196,
                0,
                Attr::BOLD,
                w,
                DEFAULT_COLOR,
            );
        }
        let result = renderer.render(&buf_3, &[], None);
        std::hint::black_box(&result);
        renderer.render(&buf, &[], None);
        frame += 1;
    });

    subheader("Full change every frame (worst case)");
    let mut buf_full = ScreenBuffer::new(w, h);
    let mut renderer_full = DiffRenderer::new(w, h);
    let base = buf.clone();
    let _ = renderer_full.render(&base, &[], None);
    let mut frame2 = 0u64;

    bench("full pipeline (full change/frame)", iters, || {
        for y in 0..h {
            buf_full.write_string(
                0,
                y as isize,
                &format!("F{:0>5} │ row {:0>3} ── full redraw", frame2 % 100000, y),
                (y as i32 % 256),
                0,
                Attr::BOLD,
                w,
                DEFAULT_COLOR,
            );
        }
        let result = renderer_full.render(&buf_full, &[], None);
        std::hint::black_box(&result);
        frame2 += 1;
    });
}

// ────────────────────────────────────────────────────────────────
// 7. Memory — Stress Test
// ────────────────────────────────────────────────────────────────
fn bench_memory_stress() {
    header("7. Memory — Stress Test");

    subheader("100 buffers (300×80)");
    let w = 300;
    let h = 80;

    let start = Instant::now();
    let buffers: Vec<ScreenBuffer> = (0..100).map(|_| ScreenBuffer::new(w, h)).collect();
    let create_time = start.elapsed().as_secs_f64();
    let total_cells = buffers.len() * w * h;
    let bytes_per_buffer = w * h * (4 + 4 + 4 + 1 + 4);
    println!(
        "  {:<50} {:>8.2} ms  ({} buffers, {} cells, ~{} MB)",
        "allocate 100 buffers",
        create_time * 1000.0,
        buffers.len(),
        total_cells,
        (buffers.len() * bytes_per_buffer) / 1_000_000,
    );

    let start = Instant::now();
    let cloned: Vec<ScreenBuffer> = buffers.iter().map(|b| b.clone()).collect();
    let clone_time = start.elapsed().as_secs_f64();
    println!(
        "  {:<50} {:>8.2} ms  ({} buffers)",
        "clone 100 buffers",
        clone_time * 1000.0,
        cloned.len(),
    );

    subheader("10K layout nodes");
    let start = Instant::now();
    let node = LayoutNode::new(LayoutProps {
        width: Some(300.0),
        height: Some(80.0),
        flex_direction: FlexDirection::Column,
        ..Default::default()
    })
    .with_children(
        (0..10_000)
            .map(|_| {
                LayoutNode::new(LayoutProps {
                    height: Some(1.0),
                    ..Default::default()
                })
                .with_natural_size(300.0, 1.0)
            })
            .collect(),
    );
    let build_time = start.elapsed().as_secs_f64();
    println!(
        "  {:<50} {:>8.2} ms",
        "build 10K-node layout tree",
        build_time * 1000.0,
    );

    let start = Instant::now();
    let result = compute_layout(&node, 300.0, 80.0);
    let compute_time = start.elapsed().as_secs_f64();
    println!(
        "  {:<50} {:>8.2} ms  ({} result nodes)",
        "compute_layout (10K nodes)",
        compute_time * 1000.0,
        1 + result.children.len(),
    );

    std::hint::black_box(&cloned);
}

fn main() {
    println!("\x1b[35m╔══════════════════════════════════════════════════════════╗");
    println!("║       storm-rs EXTREME Performance Benchmark Suite      ║");
    println!("╚══════════════════════════════════════════════════════════╝\x1b[0m");
    println!();

    bench_buffer_4k();
    bench_buffer_mega();
    bench_charwidth_1m();
    bench_diff_extreme();
    bench_layout_extreme();
    bench_real_fps();
    bench_memory_stress();

    println!("\n\x1b[35m════════════════════════════════════════════════════════════");
    println!("  Extreme benchmark complete.");
    println!("════════════════════════════════════════════════════════════\x1b[0m");
}
