//! Components demo for storm-rs using jsx! declarative DSL.

use storm_rs::jsx;

fn main() {
    println!("=== storm-rs Components Demo (jsx! DSL) ===\n");

    let primitives = jsx! {
        <Box title="Primitives" border>
            <Heading level="2">"Core Primitives"</Heading>
            <Divider />
            <Text bold>"Bold text"</Text>
            <Text>" "</Text>
            <Text italic>"Italic text"</Text>
            <Text>" "</Text>
            <Text underline>"Underlined"</Text>
            <Text>" "</Text>
            <Text dim>"Dimmed"</Text>
            <Divider />
            <Button focused>"Focused"</Button>
            <Text>" "</Text>
            <Button>"Default"</Button>
            <Text>" "</Text>
            <Button disabled>"Disabled"</Button>
            <Divider />
            <Checkbox checked>"Enabled"</Checkbox>
            <Text>" "</Text>
            <Checkbox>"Disabled"</Checkbox>
            <Divider />
            <Switch on>"Active"</Switch>
            <Text>" "</Text>
            <Switch>"Inactive"</Switch>
            <Divider />
            <Badge>"Default"</Badge>
            <Text>" "</Text>
            <Badge variant="success">"OK"</Badge>
            <Text>" "</Text>
            <Badge variant="warning">"Warn"</Badge>
            <Text>" "</Text>
            <Badge variant="error">"Err"</Badge>
            <Divider />
            <Kbd>"Ctrl+C"</Kbd>
            <Text>" "</Text>
            <Kbd>"Enter"</Kbd>
            <Text>" "</Text>
            <Kbd>"Esc"</Kbd>
            <Divider />
            <Tag>"Rust"</Tag>
            <Text>" "</Text>
            <Tag>"TUI"</Tag>
            <Divider />
            <Link href="https://storm.dev">"storm.dev"</Link>
            <Spacer />
            <Avatar>"RS"</Avatar>
        </Box>
    };
    println!("{}\n", primitives.render());

    let data_display = jsx! {
        <Box title="Data Display" border>
            <Heading level="2">"Data & Tables"</Heading>
            <Divider />
            <Text bold>"CPU:"</Text>
            <Text>" "</Text>
            <ProgressBar value="67" max="100" width="20" />
            <Spacer />
            <Text bold>"Memory:"</Text>
            <Text>" "</Text>
            <ProgressBar value="45" max="100" width="20" />
            <Divider />
            <Gauge value="72" max="100" width="24" label="CPU" />
            <Divider />
            <GradientProgress value="50" max="100" width="20" />
            <Divider />
            <Digits>"12:45"</Digits>
        </Box>
    };
    println!("{}\n", data_display.render());

    let effects = jsx! {
        <Box title="Effects" border>
            <Heading level="2">"Visual Effects"</Heading>
            <Divider />
            <GlowText>"Neon headline"</GlowText>
            <Spacer />
            <Gradient>"Gradient Title"</Gradient>
            <Spacer />
            <Shadow offset="2">"Elevated content"</Shadow>
            <Divider />
            <GradientBorder>"Bordered panel content"</GradientBorder>
        </Box>
    };
    println!("{}\n", effects.render());

    let navigation = jsx! {
        <Box title="Navigation & Selection" border>
            <Heading level="2">"Navigation"</Heading>
            <Divider />
            <Text bold>"Tabs:"</Text>
            <Spacer />
            <Text dim>"Overview | Logs | Settings (active: 1)"</Text>
            <Divider />
            <Text bold>"Breadcrumb:"</Text>
            <Spacer />
            <Text dim>"Home > Components > Navigation"</Text>
            <Divider />
            <Text bold>"Radio:"</Text>
            <Spacer />
            <Text dim>"( ) Small  (x) Medium  ( ) Large"</Text>
            <Divider />
            <SearchInput placeholder="Search components..." />
            <Spacer />
            <MaskedInput mask="###-###-####" />
        </Box>
    };
    println!("{}\n", navigation.render());

    let feedback = jsx! {
        <Box title="Feedback" border>
            <Heading level="2">"Alerts & Notifications"</Heading>
            <Divider />
            <Alert variant="success">"Deployment completed"</Alert>
            <Spacer />
            <Alert variant="warning">"Cache miss spike detected"</Alert>
            <Spacer />
            <Alert variant="error">"Worker timeout"</Alert>
            <Spacer />
            <Alert>"New update available"</Alert>
            <Divider />
            <Toast>"Config saved"</Toast>
            <Spacer />
            <Toast level="success">"Build passed"</Toast>
            <Divider />
            <Spinner type="dots" label="Loading" />
        </Box>
    };
    println!("{}\n", feedback.render());

    let layout = jsx! {
        <Box title="Layout" border>
            <Heading level="2">"Layout Components"</Heading>
            <Divider />
            <Stepper>"Plan | Implement | Verify"</Stepper>
            <Divider />
            <Collapsible title="Advanced Settings" open>"Performance and diagnostics options"</Collapsible>
            <Spacer />
            <Collapsible title="Logs">"Build logs and runtime output"</Collapsible>
            <Divider />
            <Paginator>"Page 3 of 12"</Paginator>
            <Divider />
            <Spacer />
            <Newline />
            <Text dim>"Vertical spacing above"</Text>
        </Box>
    };
    println!("{}\n", layout.render());

    let footer = jsx! {
        <Box>
            <Divider />
            <Footer>"[q] Quit  [h] Help  [p] Profile"</Footer>
        </Box>
    };
    println!("{}", footer.render());
}
