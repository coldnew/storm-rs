//! Procedural macros for Storm JSX syntax.
//!
//! The `jsx!` macro provides real JSX-like syntax:
//!
//! ```rust,ignore
//! use storm_rs::jsx;
//!
//! let tree = jsx! {
//!     <Box title="Dashboard" border>
//!         <Heading level="1">{"Welcome"}</Heading>
//!         <Text dim>{"Loading..."}</Text>
//!         <Divider />
//!         <Checkbox checked>{"Enable notifications"}</Checkbox>
//!     </Box>
//! };
//! ```

extern crate proc_macro;

mod parser;

use proc_macro::TokenStream;
use quote::quote;

#[proc_macro]
pub fn jsx(input: TokenStream) -> TokenStream {
    let tokens = proc_macro2::TokenStream::from(input);
    let nodes = match parser::parse_jsx(tokens) {
        Ok(nodes) => nodes,
        Err(e) => return e.to_compile_error().into(),
    };

    let expanded = nodes_to_tokens(&nodes);

    TokenStream::from(expanded)
}

fn nodes_to_tokens(nodes: &[parser::JsxNode]) -> proc_macro2::TokenStream {
    let mut out = proc_macro2::TokenStream::new();
    for node in nodes {
        out.extend(node_to_tokens(node));
    }
    if nodes.len() == 1 {
        out
    } else {
        quote! {
            {
                let mut __fragment = storm_rs::rsx::RsxNode::new("fragment");
                #out
                __fragment
            }
        }
    }
}

fn node_to_tokens(node: &parser::JsxNode) -> proc_macro2::TokenStream {
    match node {
        parser::JsxNode::Element(elem) => element_to_tokens(elem),
        parser::JsxNode::Text(text) => {
            let s = &text.value;
            quote! {
                storm_rs::rsx::RsxNode::text(#s)
            }
        }
        parser::JsxNode::Expr(expr) => {
            let e = &expr.value;
            quote! {
                storm_rs::rsx::RsxNode::from_expr(#e)
            }
        }
    }
}

fn child_append_tokens(child: &parser::JsxNode) -> proc_macro2::TokenStream {
    match child {
        parser::JsxNode::Element(elem) => {
            let t = element_to_tokens(elem);
            quote! { .add_child(#t) }
        }
        parser::JsxNode::Text(text) => {
            let s = &text.value;
            quote! { .add_child(storm_rs::rsx::RsxNode::text(#s)) }
        }
        parser::JsxNode::Expr(expr) => {
            let e = &expr.value;
            quote! { .add_child_expr(#e) }
        }
    }
}

fn element_to_tokens(elem: &parser::JsxElement) -> proc_macro2::TokenStream {
    let tag = &elem.tag;
    let tag_lower = tag.to_lowercase();
    let tag_lit = &tag_lower;

    let props_tokens = elem.props.iter().map(|p| {
        let key = &p.key;
        match &p.value {
            parser::PropValue::Bool => quote! { .set_prop(#key, "true") },
            parser::PropValue::Str(s) => quote! { .set_prop_value(#key, #s) },
            parser::PropValue::Expr(e) => quote! { .set_prop_value(#key, #e) },
        }
    });

    if elem.children.is_empty() && elem.self_closing {
        quote! {
            storm_rs::rsx::RsxNode::new(#tag_lit)
                #(#props_tokens)*
        }
    } else {
        let child_tokens = elem.children.iter().map(|c| child_append_tokens(c));
        quote! {
            storm_rs::rsx::RsxNode::new(#tag_lit)
                #(#props_tokens)*
                #(#child_tokens)*
        }
    }
}
