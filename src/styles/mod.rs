//! Style system for Storm components.

use std::collections::HashMap;

/// Text style properties.
#[derive(Debug, Clone, Default)]
pub struct StormTextStyleProps {
    pub bold: bool,
    pub dim: bool,
    pub italic: bool,
    pub underline: bool,
    pub strikethrough: bool,
    pub blink: bool,
    pub inverse: bool,
    pub hidden: bool,
    pub color: Option<String>,
    pub bg_color: Option<String>,
    pub underline_color: Option<String>,
    pub hyperlink: Option<String>,
    pub font_size: Option<String>,
}

/// Layout style properties.
#[derive(Debug, Clone, Default)]
pub struct StormLayoutStyleProps {
    pub width: Option<f32>,
    pub height: Option<f32>,
    pub min_width: Option<f32>,
    pub min_height: Option<f32>,
    pub max_width: Option<f32>,
    pub max_height: Option<f32>,
    pub flex_grow: f32,
    pub flex_shrink: f32,
    pub flex_basis: Option<f32>,
    pub flex_direction: Option<String>,
    pub flex_wrap: Option<String>,
    pub justify_content: Option<String>,
    pub align_items: Option<String>,
    pub align_self: Option<String>,
    pub gap: f32,
    pub row_gap: f32,
    pub column_gap: f32,
    pub padding: Option<f32>,
    pub padding_top: Option<f32>,
    pub padding_right: Option<f32>,
    pub padding_bottom: Option<f32>,
    pub padding_left: Option<f32>,
    pub margin: Option<f32>,
    pub margin_top: Option<f32>,
    pub margin_right: Option<f32>,
    pub margin_bottom: Option<f32>,
    pub margin_left: Option<f32>,
    pub overflow_x: Option<String>,
    pub overflow_y: Option<String>,
    pub display: Option<String>,
    pub position: Option<String>,
    pub top: Option<f32>,
    pub right: Option<f32>,
    pub bottom: Option<f32>,
    pub left: Option<f32>,
}

/// Container style properties.
#[derive(Debug, Clone, Default)]
pub struct StormContainerStyleProps {
    pub border_style: Option<String>,
    pub border_color: Option<String>,
    pub background_color: Option<String>,
    pub opacity: f32,
    pub z_index: Option<i32>,
    pub overflow: Option<String>,
    pub shadow: Option<String>,
}

/// Merge two box style maps.
pub fn merge_box_styles(
    a: &HashMap<String, serde_json::Value>,
    b: &HashMap<String, serde_json::Value>,
) -> HashMap<String, serde_json::Value> {
    let mut result = a.clone();
    for (k, v) in b {
        result.insert(k.clone(), v.clone());
    }
    result
}

/// Pick style props from a map.
pub fn pick_style_props(
    props: &HashMap<String, serde_json::Value>,
    allowed: &[&str],
) -> HashMap<String, serde_json::Value> {
    props
        .iter()
        .filter(|(k, _)| allowed.contains(&k.as_str()))
        .map(|(k, v)| (k.clone(), v.clone()))
        .collect()
}

/// Pick layout props from a map.
pub fn pick_layout_props(
    props: &HashMap<String, serde_json::Value>,
) -> HashMap<String, serde_json::Value> {
    let layout_keys = [
        "width",
        "height",
        "minWidth",
        "minHeight",
        "maxWidth",
        "maxHeight",
        "flexGrow",
        "flexShrink",
        "flexBasis",
        "flexDirection",
        "flexWrap",
        "justifyContent",
        "alignItems",
        "alignSelf",
        "gap",
        "rowGap",
        "columnGap",
        "padding",
        "paddingTop",
        "paddingRight",
        "paddingBottom",
        "paddingLeft",
        "margin",
        "marginTop",
        "marginRight",
        "marginBottom",
        "marginLeft",
        "overflowX",
        "overflowY",
        "display",
        "position",
        "top",
        "right",
        "bottom",
        "left",
    ];
    pick_style_props(props, &layout_keys)
}

/// Default component style values.
pub struct ComponentDefaults;

impl ComponentDefaults {
    pub fn text() -> HashMap<String, serde_json::Value> {
        let mut map = HashMap::new();
        map.insert("wrap".to_string(), serde_json::json!("wrap"));
        map
    }

    pub fn box_defaults() -> HashMap<String, serde_json::Value> {
        HashMap::new()
    }

    pub fn button_defaults() -> HashMap<String, serde_json::Value> {
        let mut map = HashMap::new();
        map.insert("focusable".to_string(), serde_json::json!(true));
        map
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_merge_styles() {
        let mut a = HashMap::new();
        a.insert("color".to_string(), serde_json::json!("red"));
        let mut b = HashMap::new();
        b.insert("bg".to_string(), serde_json::json!("blue"));

        let merged = merge_box_styles(&a, &b);
        assert_eq!(merged.len(), 2);
        assert_eq!(merged.get("color").unwrap().as_str().unwrap(), "red");
        assert_eq!(merged.get("bg").unwrap().as_str().unwrap(), "blue");
    }

    #[test]
    fn test_pick_style_props() {
        let mut props = HashMap::new();
        props.insert("color".to_string(), serde_json::json!("red"));
        props.insert("width".to_string(), serde_json::json!(100));
        props.insert("onClick".to_string(), serde_json::json!("handler"));

        let picked = pick_style_props(&props, &["color", "width"]);
        assert_eq!(picked.len(), 2);
        assert!(picked.contains_key("color"));
        assert!(picked.contains_key("width"));
    }

    #[test]
    fn test_pick_layout_props() {
        let mut props = HashMap::new();
        props.insert("width".to_string(), serde_json::json!(100));
        props.insert("color".to_string(), serde_json::json!("red"));
        props.insert("flexGrow".to_string(), serde_json::json!(1.0));

        let picked = pick_layout_props(&props);
        assert_eq!(picked.len(), 2);
        assert!(picked.contains_key("width"));
        assert!(picked.contains_key("flexGrow"));
    }
}
