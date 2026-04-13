//! Hello World - Basic storm-rs usage with jsx! DSL
//!
//! Demonstrates:
//! - jsx! macro with real JSX-like angle bracket syntax
//! - Text styling with colors and attributes
//! - Box with borders and titles
//! - Gradient and glow text effects

use storm_rs::jsx;

fn main() {
    let tree = jsx! {
        <Box title="Hello, storm-rs!" border>
            <Spacer />
            <Text bold color="cyan">"Hello, storm-rs!"</Text>
            <Spacer />
            <Text dim>"A Rust terminal UI framework"</Text>
            <Spacer />
            <Gradient>"Built with Storm"</Gradient>
            <Spacer />
            <GlowText>"Neon headline"</GlowText>
            <Spacer />
            <Box title="Status">
                <Checkbox checked>"Core engine ready"</Checkbox>
                <Checkbox checked>"Input handling ready"</Checkbox>
                <Checkbox>"SSH support (optional)"</Checkbox>
            </Box>
            <Divider />
            <Box>
                <Button focused>"Start"</Button>
                <Text>" "</Text>
                <Button>"Configure"</Button>
            </Box>
        </Box>
    };

    println!("{}", tree.render());
}
