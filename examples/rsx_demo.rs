//! JSX DSL example - demonstrates the declarative jsx! macro with real JSX syntax.

use storm_rs::jsx;

fn main() {
    let dashboard = jsx! {
        <Box title="Dashboard" border>
            <Heading level="1">"Storm TUI"</Heading>
            <Text dim>"High-performance terminal UI framework"</Text>
            <Divider />
            <Box title="Status">
                <Checkbox checked>"Core engine"</Checkbox>
                <Checkbox checked>"Input handling"</Checkbox>
                <Checkbox>"SSH support (optional)"</Checkbox>
            </Box>
            <Divider />
            <Box title="Metrics">
                <Text bold>"CPU: "</Text>
                <ProgressBar value="67" max="100" width="20" />
                <Spacer />
                <Text bold>"MEM: "</Text>
                <ProgressBar value="45" max="100" width="20" />
            </Box>
            <Divider />
            <Box>
                <Button focused>"Start"</Button>
                <Text>" "</Text>
                <Button>"Configure"</Button>
                <Text>" "</Text>
                <Button>"Quit"</Button>
            </Box>
        </Box>
    };

    println!("{}", dashboard.render());

    let alert = jsx! {
        <Alert variant="success">"All systems operational"</Alert>
    };
    println!("\n{}", alert.render());

    let user_card = jsx! {
        <Box title="User" border>
            <Box>
                <Avatar>"JS"</Avatar>
                <Text>" "</Text>
                <Text bold>"Jane Smith"</Text>
            </Box>
            <Text dim>"Software Engineer"</Text>
            <Divider />
            <Text>"Team: "</Text>
            <Tag>"Platform"</Tag>
            <Text>" "</Text>
            <Tag>"Rust"</Tag>
        </Box>
    };
    println!("\n{}", user_card.render());

    let fancy = jsx! {
        <Box title="Effects" border>
            <Gradient>"Gradient headline"</Gradient>
            <GlowText>"Glowing text"</GlowText>
            <Digits>"12:45"</Digits>
        </Box>
    };
    println!("\n{}", fancy.render());
}
