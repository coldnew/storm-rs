# storm-rs examples

## General examples

- `cargo run --example hello_world`
- `cargo run --example components_demo`
- `cargo run --example theme_demo`
- `cargo run --example input_demo`

## Strict-parity examples

These examples mirror the original TypeScript showcase templates section-by-section.

- `cargo run --example parity_showcase_primitives`
  - Source parity target: `storm/src/templates/showcase/ShowcasePrimitives.tsx`
- `cargo run --example parity_showcase_input`
  - Source parity target: `storm/src/templates/showcase/ShowcaseInput.tsx`
- `cargo run --example parity_showcase_data`
  - Source parity target: `storm/src/templates/showcase/ShowcaseData.tsx`

Notes:

- Section order, labels, and sample values are intentionally kept aligned with upstream.
- The three parity examples now use concrete Rust components for all listed sections.
