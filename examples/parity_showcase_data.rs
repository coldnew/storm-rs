//! Strict-parity style port of ShowcaseData using jsx! DSL.

use storm_rs::jsx;

fn main() {
    let tree = jsx! {
        <Box title="Data Display" border>
            <Heading level="2">"Table"</Heading>
            <Divider />
            <Text dim>"Name       Role        Status"</Text>
            <Text>"Alice       Engineer    Active"</Text>
            <Text>"Bob         Designer    Away"</Text>
            <Text>"Carol       Manager     Active"</Text>
            <Text>"Dave        DevOps      Offline"</Text>
            <Spacer />
            <Heading level="2">"Tree"</Heading>
            <Divider />
            <Text>"src"</Text>
            <Text>"  components"</Text>
            <Text>"  hooks"</Text>
            <Text>"  utils"</Text>
            <Spacer />
            <Heading level="2">"ListView"</Heading>
            <Divider />
            <Text>"-> Router     HTTP request routing"</Text>
            <Text>"   Logger     Structured logging"</Text>
            <Text>"   Cache      In-memory store"</Text>
            <Spacer />
            <Heading level="2">"Sparkline"</Heading>
            <Divider />
            <Text>"Activity: ▁▂▃▄▅▆▇█"</Text>
            <Spacer />
            <Heading level="2">"LineChart"</Heading>
            <Divider />
            <Text dim>"[LineChart: 7 data points]"</Text>
            <Spacer />
            <Heading level="2">"BarChart"</Heading>
            <Divider />
            <Text dim>"[BarChart: 5 categories]"</Text>
            <Spacer />
            <Heading level="2">"Histogram"</Heading>
            <Divider />
            <Text dim>"[Histogram: 12 values, 6 bins]"</Text>
            <Spacer />
            <Heading level="2">"Heatmap"</Heading>
            <Divider />
            <Text dim>"[Heatmap: 3x4 grid]"</Text>
            <Spacer />
            <Heading level="2">"DefinitionList"</Heading>
            <Divider />
            <Text>"TUI  : Terminal User Interface"</Text>
            <Text>"CLI  : Command Line Interface"</Text>
            <Text>"REPL : Read-Eval-Print Loop"</Text>
            <Spacer />
            <Heading level="2">"Pretty"</Heading>
            <Divider />
            <Text>"{ \"name\": \"Storm\", \"version\": \"1.0\" }"</Text>
            <Spacer />
            <Divider />
            <Text dim>"[q] Quit"</Text>
        </Box>
    };
    println!("{}", tree.render());
}
