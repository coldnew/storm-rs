//! Strict-parity style port of ShowcasePrimitives using jsx! DSL.

use storm_rs::jsx;

fn main() {
    let tree = jsx! {
        <Box title="Core Primitives" border>
            <Heading level="1">"Text"</Heading>
            <Divider />
            <Text bold>"Hello Storm!"</Text>
            <Spacer />
            <Heading level="1">"Divider"</Heading>
            <Divider />
            <Divider style="double" />
            <Spacer />
            <Heading level="1">"Link"</Heading>
            <Spacer />
            <Link href="https://storm.dev">"storm.dev"</Link>
            <Spacer />
            <Heading level="1">"Kbd"</Heading>
            <Spacer />
            <Kbd>"Ctrl+C"</Kbd>
            <Text>" "</Text>
            <Kbd>"Enter"</Kbd>
            <Text>" "</Text>
            <Kbd>"Esc"</Kbd>
            <Spacer />
            <Heading level="1">"Badge"</Heading>
            <Spacer />
            <Badge>"default"</Badge>
            <Text>" "</Text>
            <Badge variant="success">"success"</Badge>
            <Text>" "</Text>
            <Badge variant="warning">"warning"</Badge>
            <Text>" "</Text>
            <Badge variant="error">"error"</Badge>
            <Text>" "</Text>
            <Badge variant="info">"info"</Badge>
            <Spacer />
            <Heading level="1">"Tag"</Heading>
            <Spacer />
            <Tag>"TypeScript"</Tag>
            <Text>" "</Text>
            <Tag>"React"</Tag>
            <Text>" "</Text>
            <Tag>"TUI"</Tag>
            <Spacer />
            <Heading level="1">"Avatar"</Heading>
            <Spacer />
            <Avatar>"JS"</Avatar>
            <Text>"   "</Text>
            <Avatar>"TS"</Avatar>
            <Spacer />
            <Heading level="1">"Breadcrumb"</Heading>
            <Spacer />
            <Text>"Home > Components > Primitives"</Text>
            <Spacer />
            <Divider />
            <Text dim>"[q] Quit"</Text>
        </Box>
    };
    println!("{}", tree.render());
}
