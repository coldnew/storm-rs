//! Input parsing and input manager demo with jsx! DSL.

use storm_rs::input::{parse_keys, parse_mouse_sequence, InputEvent, InputManager};
use storm_rs::jsx;

fn main() {
    let keys = parse_keys(b"a\x1b[A\x7f");
    println!("Parsed key events: {}", keys.len());
    for event in &keys {
        println!(
            "  key={:?} ctrl={} alt={} seq={:?}",
            event.name, event.ctrl, event.alt, event.sequence
        );
    }

    if let Some(mouse) = parse_mouse_sequence(b"\x1b[M\x20\x21\x21") {
        println!(
            "Mouse: {:?} {:?} at ({}, {})",
            mouse.button, mouse.action, mouse.x, mouse.y
        );
    }

    let mut manager = InputManager::new();
    manager.on_key("q", |ev| {
        println!("Handled key binding: {:?}", ev.name);
        true
    });
    manager.on_paste(|paste| {
        println!("Pasted {} bytes", paste.text.len());
        true
    });

    let events = manager.process_input(b"q");
    println!("Unconsumed events after handler: {}", events.len());

    let paste_sequence = b"\x1b[200~hello from paste\x1b[201~";
    let paste_events = manager.process_input(paste_sequence);
    let paste_count = paste_events
        .iter()
        .filter(|e| matches!(e, InputEvent::Paste(_)))
        .count();
    println!("Paste events emitted: {}", paste_count);

    println!("\n");
    let input_ui = jsx! {
        <Box title="Input Components" border>
            <Text bold>"Keyboard & Mouse Demo"</Text>
            <Divider />
            <Text dim>"Press keys to interact"</Text>
            <Spacer />
            <Kbd>"Ctrl+C"</Kbd>
            <Text>" "</Text>
            <Kbd>"Enter"</Kbd>
            <Text>" "</Text>
            <Kbd>"Esc"</Kbd>
            <Divider />
            <TextInput placeholder="Type here..." />
            <Spacer />
            <SearchInput placeholder="Search commands..." />
            <Spacer />
            <MaskedInput mask="###-###-####" />
        </Box>
    };
    println!("{}", input_ui.render());
}
