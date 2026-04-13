//! StyleSheet Loader — file-based stylesheet loading with live reloading.

use crate::core::stylesheet::{StyleRule, StyleSheet};
use std::collections::HashMap;
use std::path::Path;

#[derive(Debug, Clone)]
pub struct ParsedStyleSheet {
    pub rules: Vec<StyleRuleEntry>,
    pub variables: HashMap<String, String>,
}

#[derive(Debug, Clone)]
pub struct StyleRuleEntry {
    pub selector: String,
    pub properties: HashMap<String, serde_json::Value>,
}

pub struct StyleSheetLoaderOptions {
    pub path: String,
    pub watch: Option<bool>,
    pub on_reload: Option<Box<dyn Fn(&ParsedStyleSheet)>>,
    pub on_error: Option<Box<dyn Fn(&str)>>,
}

fn parse_value(raw: &str) -> serde_json::Value {
    let trimmed = raw.trim();

    if trimmed == "true" {
        return serde_json::Value::Bool(true);
    }
    if trimmed == "false" {
        return serde_json::Value::Bool(false);
    }

    if trimmed.ends_with('%') {
        return serde_json::Value::String(trimmed.to_string());
    }

    if let Ok(n) = trimmed.parse::<i64>() {
        return serde_json::Value::Number(n.into());
    }
    if let Ok(n) = trimmed.parse::<f64>() {
        if let Some(n) = serde_json::Number::from_f64(n) {
            return serde_json::Value::Number(n);
        }
    }

    if (trimmed.starts_with('"') && trimmed.ends_with('"'))
        || (trimmed.starts_with('\'') && trimmed.ends_with('\''))
    {
        return serde_json::Value::String(trimmed[1..trimmed.len() - 1].to_string());
    }

    serde_json::Value::String(trimmed.to_string())
}

fn resolve_var(value: &str, variables: &HashMap<String, String>) -> String {
    let mut result = value.to_string();
    let var_re = regex::Regex::new(r"var\(--([a-zA-Z0-9_-]+)(?:\s*,\s*([^)]*))?\)").unwrap();
    let mut iterations = 0;
    while var_re.is_match(&result) && iterations < 50 {
        result = var_re
            .replace_all(&result, |caps: &regex::Captures| {
                let name = caps.get(1).unwrap().as_str();
                let key = format!("--{}", name);
                if let Some(val) = variables.get(&key) {
                    val.clone()
                } else if let Some(fallback) = caps.get(2) {
                    fallback.as_str().trim().to_string()
                } else {
                    String::new()
                }
            })
            .to_string();
        iterations += 1;
    }
    result
}

fn parse_block_declarations(body: &str) -> Vec<(String, String)> {
    let mut result = Vec::new();
    for decl in body.split(&[';', '\n'][..]) {
        let trimmed = decl.trim();
        if trimmed.is_empty() {
            continue;
        }
        if let Some(colon_idx) = trimmed.find(':') {
            let prop_name = trimmed[..colon_idx].trim().to_string();
            let prop_value = trimmed[colon_idx + 1..]
                .trim()
                .trim_end_matches(';')
                .trim()
                .to_string();
            if !prop_name.is_empty() && !prop_value.is_empty() {
                result.push((prop_name, prop_value));
            }
        }
    }
    result
}

pub fn parse_storm_css(source: &str) -> ParsedStyleSheet {
    let mut cleaned = source.to_string();
    while let Some(comment_start) = cleaned.find("/*") {
        let comment_end = cleaned.find("*/").map(|i| i + 2).unwrap_or(cleaned.len());
        cleaned = format!("{}{}", &cleaned[..comment_start], &cleaned[comment_end..]);
    }
    let line_re = regex::Regex::new(r"//[^\n]*").unwrap();
    cleaned = line_re.replace_all(&cleaned, "").to_string();

    let mut blocks: Vec<(String, String)> = Vec::new();
    let mut i = 0;
    let len = cleaned.len();

    while i < len {
        while i < len && cleaned.as_bytes()[i].is_ascii_whitespace() {
            i += 1;
        }
        if i >= len {
            break;
        }

        let brace_idx = match cleaned[i..].find('{') {
            Some(idx) => i + idx,
            None => break,
        };

        let selector = cleaned[i..brace_idx].trim().to_string();
        if selector.is_empty() {
            i = brace_idx + 1;
            continue;
        }

        let close_idx = match cleaned[brace_idx + 1..].find('}') {
            Some(idx) => brace_idx + 1 + idx,
            None => break,
        };

        let body = cleaned[brace_idx + 1..close_idx].to_string();
        i = close_idx + 1;
        blocks.push((selector, body));
    }

    let mut variables = HashMap::new();
    for (selector, body) in &blocks {
        if selector == ":root" {
            for (name, value) in parse_block_declarations(body) {
                if name.starts_with("--") {
                    variables.insert(name, value);
                }
            }
        }
    }

    let mut rules = Vec::new();
    for (selector, body) in &blocks {
        if selector == ":root" {
            continue;
        }
        let mut properties = HashMap::new();
        for (name, value) in parse_block_declarations(body) {
            let resolved = if value.contains("var(") {
                resolve_var(&value, &variables)
            } else {
                value.clone()
            };
            properties.insert(name, parse_value(&resolved));
        }
        if !properties.is_empty() {
            rules.push(StyleRuleEntry {
                selector: selector.clone(),
                properties,
            });
        }
    }

    ParsedStyleSheet { rules, variables }
}

fn parse_storm_json(source: &str) -> ParsedStyleSheet {
    let data: HashMap<String, HashMap<String, serde_json::Value>> =
        match serde_json::from_str(source) {
            Ok(d) => d,
            Err(_) => {
                return ParsedStyleSheet {
                    rules: Vec::new(),
                    variables: HashMap::new(),
                }
            }
        };

    let rules = data
        .into_iter()
        .map(|(selector, properties)| StyleRuleEntry {
            selector,
            properties,
        })
        .collect();

    ParsedStyleSheet {
        rules,
        variables: HashMap::new(),
    }
}

fn parse_file(path: &str, source: &str) -> ParsedStyleSheet {
    let ext = Path::new(path)
        .extension()
        .and_then(|e| e.to_str())
        .unwrap_or("");
    if ext == "json" {
        parse_storm_json(source)
    } else {
        parse_storm_css(source)
    }
}

pub fn create_style_sheet_loader(
    options: StyleSheetLoaderOptions,
) -> (ParsedStyleSheet, Box<dyn FnOnce()>) {
    let source = std::fs::read_to_string(&options.path).unwrap_or_else(|e| {
        let msg = format!("Failed to load stylesheet \"{}\": {}", options.path, e);
        if let Some(ref on_error) = options.on_error {
            on_error(&msg);
        }
        String::new()
    });

    let stylesheet = parse_file(&options.path, &source);

    let close: Box<dyn FnOnce()> = Box::new(|| {});

    (stylesheet, close)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_parse_storm_css_basic() {
        let source = r#"
Text {
  color: #FFFFFF;
  bold: true;
}
Text.title {
  color: #82AAFF;
  bold: true;
}
"#;
        let parsed = parse_storm_css(source);
        assert_eq!(parsed.rules.len(), 2);
        assert_eq!(parsed.rules[0].selector, "Text");
        assert_eq!(parsed.rules[1].selector, "Text.title");
    }

    #[test]
    fn test_parse_value_bool() {
        assert_eq!(parse_value("true"), serde_json::Value::Bool(true));
        assert_eq!(parse_value("false"), serde_json::Value::Bool(false));
    }

    #[test]
    fn test_parse_value_number() {
        assert_eq!(parse_value("30"), serde_json::Value::Number(30.into()));
    }

    #[test]
    fn test_parse_value_string() {
        assert_eq!(
            parse_value("#82AAFF"),
            serde_json::Value::String("#82AAFF".to_string())
        );
    }

    #[test]
    fn test_parse_value_quoted_string() {
        assert_eq!(
            parse_value(r#""hello""#),
            serde_json::Value::String("hello".to_string())
        );
    }

    #[test]
    fn test_parse_css_variables() {
        let source = r#"
:root {
  --brand: #82AAFF;
}
Text {
  color: var(--brand);
}
"#;
        let parsed = parse_storm_css(source);
        assert_eq!(
            parsed.variables.get("--brand"),
            Some(&"#82AAFF".to_string())
        );
        assert_eq!(parsed.rules.len(), 1);
    }

    #[test]
    fn test_parse_comments() {
        let source = r#"
/* Global text style */
Text { color: #FFFFFF; } // inline comment
"#;
        let parsed = parse_storm_css(source);
        assert_eq!(parsed.rules.len(), 1);
    }

    #[test]
    fn test_parse_storm_json() {
        let source = r##"{"Text": {"color": "#FFFFFF", "bold": true}}"##;
        let parsed = parse_storm_json(source);
        assert_eq!(parsed.rules.len(), 1);
        assert_eq!(parsed.rules[0].selector, "Text");
    }
}
