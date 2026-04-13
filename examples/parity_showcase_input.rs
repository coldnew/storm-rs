//! Strict-parity style port of ShowcaseInput using jsx! DSL.

use storm_rs::jsx;

fn main() {
    let tree = jsx! {
        <Box title="Input Controls" border>
            <Heading level="2">"TextInput"</Heading>
            <Spacer />
            <TextInput placeholder="Type here..." />
            <Spacer />
            <Heading level="2">"Button"</Heading>
            <Spacer />
            <Button>"Submit"</Button>
            <Text>" "</Text>
            <Button disabled>"Loading..."</Button>
            <Spacer />
            <Heading level="2">"Checkbox"</Heading>
            <Spacer />
            <Checkbox>"Enable notifications"</Checkbox>
            <Spacer />
            <Heading level="2">"Switch"</Heading>
            <Spacer />
            <Switch>"Dark mode"</Switch>
            <Spacer />
            <Heading level="2">"RadioGroup"</Heading>
            <Spacer />
            <Text>"( ) Small  (x) Medium  ( ) Large"</Text>
            <Spacer />
            <Heading level="2">"SearchInput"</Heading>
            <Spacer />
            <SearchInput placeholder="Search components..." />
            <Spacer />
            <Heading level="2">"MaskedInput"</Heading>
            <Spacer />
            <MaskedInput mask="###-###-####" />
            <Spacer />
            <Heading level="2">"Form"</Heading>
            <Spacer />
            <Text>"Name : [Enter name]"</Text>
            <Text>"Email : [user@example.com]"</Text>
            <Spacer />
            <Heading level="2">"Menu"</Heading>
            <Spacer />
            <Text>"  Dashboard"</Text>
            <Text>"> Settings"</Text>
            <Text>"  Logout"</Text>
            <Spacer />
            <Heading level="2">"DatePicker"</Heading>
            <Spacer />
            <Text>"[2026-04-07]"</Text>
            <Spacer />
            <Heading level="2">"Calendar"</Heading>
            <Spacer />
            <Text dim>"April 2026 (selected: 7)"</Text>
            <Spacer />
            <Heading level="2">"StatusMessage"</Heading>
            <Spacer />
            <Alert variant="success">"Build completed"</Alert>
            <Spacer />
            <Heading level="2">"LoadingIndicator"</Heading>
            <Spacer />
            <Spinner type="dots" />
            <Text>" "</Text>
            <Text dim>"Loading project..."</Text>
            <Spacer />
            <Divider />
            <Text dim>"[Ctrl+Q] Quit"</Text>
        </Box>
    };
    println!("{}", tree.render());
}
