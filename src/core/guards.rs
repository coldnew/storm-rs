//! Guards and limits for the render engine.

pub const MAX_LAYOUT_DEPTH: usize = 100;
pub const MAX_CHILDREN: usize = 10_000;
pub const MAX_BUFFER_WIDTH: usize = 1000;
pub const MAX_BUFFER_HEIGHT: usize = 500;

pub fn clamp_dimension(value: f64, max: f64) -> f64 {
    if !value.is_finite() || value < 0.0 {
        return 0.0;
    }
    value.min(max)
}

pub fn validate_layout_props(
    props: &std::collections::HashMap<String, serde_json::Value>,
) -> Result<(), String> {
    let non_negative_keys = [
        "width",
        "height",
        "minWidth",
        "minHeight",
        "maxWidth",
        "maxHeight",
        "flex",
        "flexGrow",
        "flexShrink",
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
    ];
    for key in non_negative_keys {
        if let Some(val) = props.get(key) {
            if let Some(n) = val.as_f64() {
                if n < 0.0 {
                    return Err(format!(
                        "Invalid layout prop \"{}\": must be non-negative, got {}",
                        key, n
                    ));
                }
            }
        }
    }
    Ok(())
}
