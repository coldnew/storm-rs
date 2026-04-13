//! Theme demo for storm-rs with jsx! DSL.

use std::collections::HashMap;

use storm_rs::jsx;
use storm_rs::theme::{create_theme_preset, extend_theme, parse_theme_json, serialize_theme};

fn main() {
    let arctic = create_theme_preset("arctic");
    println!("Preset: {}", arctic.name);
    println!("Primary color: {}", arctic.colors.brand.primary);

    let mut ext = HashMap::new();
    ext.insert(
        "appName".to_string(),
        serde_json::json!("storm-rs examples"),
    );
    let extended = extend_theme(&arctic, ext);
    println!("Has extension keys: {}", extended.extensions.len());

    let json = serialize_theme(&extended).expect("serialize theme");
    println!("Serialized bytes: {}", json.len());

    let parsed = parse_theme_json(&json).expect("parse theme");
    println!("Round-trip theme name: {}", parsed.name);

    println!("\n");
    let preview = jsx! {
        <Box title="Theme: Arctic" border>
            <Text bold>"Color Palette"</Text>
            <Divider />
            <Badge variant="info">"Primary"</Badge>
            <Text>" "</Text>
            <Badge variant="success">"Success"</Badge>
            <Text>" "</Text>
            <Badge variant="warning">"Warning"</Badge>
            <Text>" "</Text>
            <Badge variant="error">"Error"</Badge>
            <Divider />
            <Gradient>"Gradient text sample"</Gradient>
            <Spacer />
            <GlowText>"Glowing accent text"</GlowText>
        </Box>
    };
    println!("{}", preview.render());
}
