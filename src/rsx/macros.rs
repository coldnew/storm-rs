//! RSX macro - declarative DSL for building component trees.
//!
//! # Syntax
//!
//! The `rsx!` macro uses a Rust-idiomatic function-call syntax:
//!
//! - **Self-closing**: `Spacer()`
//! - **With props**: `Text(bold, color = "red")`
//! - **With children**: `Box(title = "Panel") { Text(bold) { "Hello" } }`
//! - **Text content**: `{ "literal" }` or `{ expr }`
//!
//! # Example
//!
//! ```rust
//! use storm_rs::rsx;
//!
//! let tree = rsx! {
//!     Box(title = "Dashboard", border) {
//!         Heading(level = 1) { "Welcome" }
//!         Text(dim) { "Loading..." }
//!         Divider()
//!         Box() {
//!             Checkbox(checked) { "Enable notifications" }
//!             Button(focused) { "Save" }
//!         }
//!     }
//! };
//!
//! let _rendered = tree.render();
//! ```

/// The `rsx!` macro provides declarative syntax for building Storm
/// component trees using `RsxNode`.
///
/// Component tag names are PascalCase (Box, Text, Button, etc.) and
/// are automatically lowercased to match the internal tag registry.
#[macro_export]
macro_rules! rsx {
    // Empty tree
    () => { $crate::rsx::RsxNode::new("box") };

    // Tag with no props, no children (self-closing-like)
    ($Tag:ident ()) => {{
        $crate::rsx::RsxNode::new(stringify!($Tag).to_lowercase().as_str())
    }};

    // Tag with no props, with children in braces
    ($Tag:ident () { $($child:tt)* }) => {{
        let mut __node = $crate::rsx::RsxNode::new(stringify!($Tag).to_lowercase().as_str());
        rsx!(@push_children __node $($child)*);
        __node
    }};

    // Tag with props only, no children
    ($Tag:ident ( $($prop:ident $(= $val:expr)?),* $(,)? )) => {{
        let mut __node = $crate::rsx::RsxNode::new(stringify!($Tag).to_lowercase().as_str());
        $(
            rsx!(@apply_prop __node $prop $(= $val)?);
        )*
        __node
    }};

    // Tag with props and children
    ($Tag:ident ( $($prop:ident $(= $val:expr)?),* $(,)? ) { $($child:tt)* }) => {{
        let mut __node = $crate::rsx::RsxNode::new(stringify!($Tag).to_lowercase().as_str());
        $(
            rsx!(@apply_prop __node $prop $(= $val)?);
        )*
        rsx!(@push_children __node $($child)*);
        __node
    }};

    // Apply prop with value
    (@apply_prop $node:ident $prop:ident = $val:expr) => {
        $node = $node.set_prop_value(stringify!($prop), $val);
    };

    // Apply boolean prop (no value)
    (@apply_prop $node:ident $prop:ident) => {
        $node = $node.set_prop(stringify!($prop), "true");
    };

    // Push children: string literal
    (@push_children $node:ident $text:literal $($rest:tt)*) => {
        $node = $node.add_child($crate::rsx::RsxNode::text($text));
        rsx!(@push_children $node $($rest)*);
    };

    // Push children: expression interpolation
    (@push_children $node:ident { $expr:expr } $($rest:tt)*) => {
        $node = $node.add_child($crate::rsx::RsxNode::text(&$expr.to_string()));
        rsx!(@push_children $node $($rest)*);
    };

    // Push children: nested tag
    (@push_children $node:ident $Tag:ident () { $($inner:tt)* } $($rest:tt)*) => {
        $node = $node.add_child(rsx!($Tag () { $($inner)* }));
        rsx!(@push_children $node $($rest)*);
    };

    // Push children: nested tag with props and children
    (@push_children $node:ident $Tag:ident ( $($prop:ident $(= $val:expr)?),* $(,)? ) { $($inner:tt)* } $($rest:tt)*) => {
        $node = $node.add_child(rsx!($Tag ( $($prop $(= $val)?),* ) { $($inner)* }));
        rsx!(@push_children $node $($rest)*);
    };

    // Push children: self-closing nested tag
    (@push_children $node:ident $Tag:ident () $($rest:tt)*) => {
        $node = $node.add_child(rsx!($Tag ()));
        rsx!(@push_children $node $($rest)*);
    };

    // Push children: self-closing with props
    (@push_children $node:ident $Tag:ident ( $($prop:ident $(= $val:expr)?),* $(,)? ) $($rest:tt)*) => {
        $node = $node.add_child(rsx!($Tag ( $($prop $(= $val)?),* )));
        rsx!(@push_children $node $($rest)*);
    };

    // Terminal: no more children
    (@push_children $node:ident) => {};
}

#[cfg(test)]
mod tests {
    use crate::rsx::RsxNode;

    #[test]
    fn test_rsx_text_with_bool_prop() {
        let node = rsx!(Text(bold) { "Hello" });
        assert_eq!(node.tag, "text");
        assert!(node.has_prop("bold"));
    }

    #[test]
    fn test_rsx_box_with_props() {
        let node = rsx!(Box(title = "Panel", border) { "Content" });
        assert_eq!(node.tag, "box");
        assert_eq!(node.get_prop("title"), Some("Panel"));
        assert!(node.has_prop("border"));
    }

    #[test]
    fn test_rsx_self_closing() {
        let node = rsx!(Spacer());
        assert_eq!(node.tag, "spacer");
    }

    #[test]
    fn test_rsx_nested() {
        let node = rsx! {
            Box(title = "Root") {
                Text(bold) { "Hello" }
                Spacer()
            }
        };
        assert_eq!(node.tag, "box");
        assert_eq!(node.children.len(), 2);
        assert_eq!(node.children[0].tag, "text");
    }

    #[test]
    fn test_rsx_prop_expression() {
        let my_width = 42;
        let node = rsx!(Box(width = my_width) { "Content" });
        assert_eq!(node.get_prop("width"), Some("42"));
    }

    #[test]
    fn test_rsx_render_full_tree() {
        let node = rsx! {
            Box(title = "Test", border) {
                Text(bold) { "Hello" }
                Divider()
                Text(dim) { "subtle" }
            }
        };
        let out = node.render();
        assert!(out.contains("Test"));
        assert!(out.contains("Hello"));
        assert!(out.contains("\x1b[1m"));
        assert!(out.contains("subtle"));
    }

    #[test]
    fn test_rsx_checkbox() {
        let node = rsx!(Checkbox(checked) { "Done" });
        let out = node.render();
        assert!(out.contains("[x]"));
        assert!(out.contains("Done"));
    }

    #[test]
    fn test_rsx_progress_bar() {
        let node = rsx!(ProgressBar(value = "75", max = "100", width = "10"));
        let out = node.render();
        assert!(out.contains("█"));
        assert!(out.contains("75%"));
    }

    #[test]
    fn test_rsx_deeply_nested() {
        let node = rsx! {
            Box(title = "Outer") {
                Box(title = "Inner") {
                    Text(bold) { "Deep" }
                }
            }
        };
        assert_eq!(node.tag, "box");
        assert_eq!(node.children.len(), 1);
        assert_eq!(node.children[0].children.len(), 1);
        assert_eq!(
            node.children[0].children[0].children[0].text,
            Some("Deep".to_string())
        );
    }

    #[test]
    fn test_rsx_expression_child() {
        let name = "Storm";
        let node = rsx!(Text() { { format!("Hello, {}!", name) } });
        let out = node.render();
        assert!(out.contains("Hello, Storm!"));
    }

    #[test]
    fn test_rsx_mixed_children() {
        let node = rsx! {
            Box() {
                Text(bold) { "Label:" }
                " "
                Text(color = "green") { "value" }
            }
        };
        assert_eq!(node.children.len(), 3);
    }
}
