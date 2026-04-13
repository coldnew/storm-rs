//! Widgets demo for AI/dev widgets using jsx! DSL.

use storm_rs::jsx;

fn main() {
    println!("=== storm-rs Widgets Demo (jsx! DSL) ===\n");

    let ai_widgets = jsx! {
        <Box title="AI Widgets" border>
            <Heading level="2">"AI Interaction"</Heading>
            <Divider />
            <BlinkDot />
            <Text>" "</Text>
            <Text bold>"Assistant is thinking..."</Text>
            <Divider />
            <Text dim>"Token stream:"</Text>
            <Spacer />
            <Text>"Plan implement verify"</Text>
            <Divider />
            <ShimmerText>"Generating response..."</ShimmerText>
            <Divider />
            <CommandBlock>"cargo test"</CommandBlock>
            <Spacer />
            <Text dim>"exit: 0 | 236 passed"</Text>
        </Box>
    };
    println!("{}\n", ai_widgets.render());

    let dev_widgets = jsx! {
        <Box title="Dev Widgets" border>
            <Heading level="2">"Developer Tools"</Heading>
            <Divider />
            <Text bold>"Performance HUD"</Text>
            <Spacer />
            <Text dim>"fps: 59.8hz | frame: 16.4ms"</Text>
            <Divider />
            <Text bold>"Context Window"</Text>
            <Spacer />
            <ProgressBar value="42" max="100" width="24" />
            <Text>" 54k/128k tokens"</Text>
            <Divider />
            <Text bold>"Cost Tracker"</Text>
            <Spacer />
            <Text>"Input: $0.36 | Output: $0.68 | Total: $1.04"</Text>
            <Divider />
            <Heading level="3">"Syntax Highlight"</Heading>
            <Spacer />
            <Text color="green">"fn"</Text>
            <Text>" main() { "</Text>
            <Text color="cyan">"let"</Text>
            <Text>" x = "</Text>
            <Text color="yellow">"true"</Text>
            <Text>"; }"</Text>
        </Box>
    };
    println!("{}\n", dev_widgets.render());

    let status = jsx! {
        <Box title="Status Line" border>
            <Text bold>"Model:"</Text>
            <Text>" "</Text>
            <Tag>"GPT-4"</Tag>
            <Spacer />
            <Text bold>"Status:"</Text>
            <Text>" "</Text>
            <Badge variant="success">"Ready"</Badge>
            <Divider />
            <GradientProgress value="78" max="100" width="20" />
            <Text>" "</Text>
            <Text dim>"78% complete"</Text>
        </Box>
    };
    println!("{}", status.render());
}
