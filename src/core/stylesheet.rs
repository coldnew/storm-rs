//! StyleSheet — CSS-like styling for terminal components.
//!
//! Supports type selectors, class selectors, ID selectors, state pseudo-classes,
//! and descendant combinators. Styles cascade with specificity.

use std::collections::{HashMap, HashSet};

#[derive(Debug, Clone, Default)]
pub struct StyleRule {
    pub color: Option<String>,
    pub background_color: Option<String>,
    pub bold: Option<bool>,
    pub dim: Option<bool>,
    pub italic: Option<bool>,
    pub underline: Option<bool>,
    pub strikethrough: Option<bool>,
    pub inverse: Option<bool>,
    pub border_style: Option<String>,
    pub border_color: Option<String>,
    pub padding: Option<f32>,
    pub padding_x: Option<f32>,
    pub padding_y: Option<f32>,
    pub margin: Option<f32>,
    pub margin_x: Option<f32>,
    pub margin_y: Option<f32>,
    pub gap: Option<f32>,
    pub flex: Option<f32>,
    pub flex_direction: Option<String>,
    pub align_items: Option<String>,
    pub justify_content: Option<String>,
}

impl StyleRule {
    pub fn merge(base: &StyleRule, override_rule: &StyleRule) -> StyleRule {
        StyleRule {
            color: override_rule.color.clone().or_else(|| base.color.clone()),
            background_color: override_rule
                .background_color
                .clone()
                .or_else(|| base.background_color.clone()),
            bold: override_rule.bold.or(base.bold),
            dim: override_rule.dim.or(base.dim),
            italic: override_rule.italic.or(base.italic),
            underline: override_rule.underline.or(base.underline),
            strikethrough: override_rule.strikethrough.or(base.strikethrough),
            inverse: override_rule.inverse.or(base.inverse),
            border_style: override_rule
                .border_style
                .clone()
                .or_else(|| base.border_style.clone()),
            border_color: override_rule
                .border_color
                .clone()
                .or_else(|| base.border_color.clone()),
            padding: override_rule.padding.or(base.padding),
            padding_x: override_rule.padding_x.or(base.padding_x),
            padding_y: override_rule.padding_y.or(base.padding_y),
            margin: override_rule.margin.or(base.margin),
            margin_x: override_rule.margin_x.or(base.margin_x),
            margin_y: override_rule.margin_y.or(base.margin_y),
            gap: override_rule.gap.or(base.gap),
            flex: override_rule.flex.or(base.flex),
            flex_direction: override_rule
                .flex_direction
                .clone()
                .or_else(|| base.flex_direction.clone()),
            align_items: override_rule
                .align_items
                .clone()
                .or_else(|| base.align_items.clone()),
            justify_content: override_rule
                .justify_content
                .clone()
                .or_else(|| base.justify_content.clone()),
        }
    }
}

#[derive(Debug, Clone)]
struct SelectorSegment {
    type_name: Option<String>,
    id: Option<String>,
    classes: Vec<String>,
    pseudos: Vec<String>,
}

#[derive(Debug, Clone)]
struct ParsedSelector {
    segments: Vec<SelectorSegment>,
    specificity: usize,
}

fn parse_segment(raw: &str) -> Option<SelectorSegment> {
    let pseudo_parts: Vec<&str> = raw.split(':').collect();
    let main_part = pseudo_parts.first()?;
    let pseudos: Vec<String> = pseudo_parts[1..]
        .iter()
        .map(|s| s.to_string())
        .filter(|s| !s.is_empty())
        .collect();

    let mut id: Option<String> = None;
    let mut remaining = main_part.to_string();

    if let Some(hash_idx) = remaining.find('#') {
        let after_hash = &remaining[hash_idx + 1..];
        if let Some(dot_in_id) = after_hash.find('.') {
            id = Some(after_hash[..dot_in_id].to_string());
            remaining = format!("{}{}", &remaining[..hash_idx], &after_hash[dot_in_id..]);
        } else {
            id = Some(after_hash.to_string());
            remaining = remaining[..hash_idx].to_string();
        }
    }

    let class_parts: Vec<&str> = remaining.split('.').collect();
    let type_part = class_parts.first().unwrap_or(&"");
    let classes: Vec<String> = class_parts[1..]
        .iter()
        .map(|s| s.to_string())
        .filter(|s| !s.is_empty())
        .collect();

    Some(SelectorSegment {
        type_name: if type_part.is_empty() {
            None
        } else {
            Some(type_part.to_string())
        },
        id,
        classes,
        pseudos,
    })
}

fn compute_specificity(segments: &[SelectorSegment]) -> usize {
    let mut score = 0;
    for seg in segments {
        if seg.id.is_some() {
            score += 100;
        }
        if seg.type_name.is_some() {
            score += 1;
        }
        score += seg.classes.len() * 10;
        score += seg.pseudos.len() * 10;
    }
    score
}

fn parse_selector(selector: &str) -> Option<ParsedSelector> {
    let parts: Vec<&str> = selector.trim().split_whitespace().collect();
    let mut segments = Vec::new();

    for part in parts {
        let seg = parse_segment(part)?;
        segments.push(seg);
    }

    if segments.is_empty() {
        return None;
    }

    Some(ParsedSelector {
        specificity: compute_specificity(&segments),
        segments,
    })
}

#[derive(Debug, Clone)]
struct AncestorInfo {
    type_name: String,
    class_names: HashSet<String>,
    id: Option<String>,
}

fn parse_ancestors(raw: &[String]) -> Vec<AncestorInfo> {
    raw.iter()
        .map(|s| {
            let mut id: Option<String> = None;
            let mut remaining = s.clone();

            if let Some(hash_idx) = remaining.find('#') {
                let after_hash = &remaining[hash_idx + 1..];
                if let Some(dot_in_id) = after_hash.find('.') {
                    id = Some(after_hash[..dot_in_id].to_string());
                    remaining = format!("{}{}", &remaining[..hash_idx], &after_hash[dot_in_id..]);
                } else {
                    id = Some(after_hash.to_string());
                    remaining = remaining[..hash_idx].to_string();
                }
            }

            let dot_idx = remaining.find('.');
            match dot_idx {
                None => AncestorInfo {
                    type_name: remaining,
                    class_names: HashSet::new(),
                    id,
                },
                Some(idx) => {
                    let type_name = remaining[..idx].to_string();
                    let classes: HashSet<String> = remaining[idx + 1..]
                        .split('.')
                        .map(String::from)
                        .filter(|s| !s.is_empty())
                        .collect();
                    AncestorInfo {
                        type_name,
                        class_names: classes,
                        id,
                    }
                }
            }
        })
        .collect()
}

fn segment_matches(
    seg: &SelectorSegment,
    type_name: &str,
    class_names: &HashSet<String>,
    states: &HashSet<String>,
    id: Option<&str>,
) -> bool {
    if let Some(ref seg_type) = seg.type_name {
        if seg_type != type_name {
            return false;
        }
    }
    if let Some(ref seg_id) = seg.id {
        if id.map_or(true, |v| v != seg_id) {
            return false;
        }
    }
    for cls in &seg.classes {
        if !class_names.contains(cls) {
            return false;
        }
    }
    for pseudo in &seg.pseudos {
        if !states.contains(pseudo) {
            return false;
        }
    }
    true
}

fn selector_matches(
    parsed: &ParsedSelector,
    type_name: &str,
    class_names: &HashSet<String>,
    states: &HashSet<String>,
    ancestors: &[AncestorInfo],
    id: Option<&str>,
) -> bool {
    let segments = &parsed.segments;
    if segments.is_empty() {
        return false;
    }

    let target_seg = &segments[segments.len() - 1];
    if !segment_matches(target_seg, type_name, class_names, states, id) {
        return false;
    }

    if segments.len() == 1 {
        return true;
    }

    let ancestor_segs = &segments[..segments.len() - 1];
    let mut seg_idx = ancestor_segs.len() as isize - 1;
    let empty_states = HashSet::new();

    for i in (0..ancestors.len()).rev() {
        if seg_idx < 0 {
            break;
        }
        let anc = &ancestors[i];
        let seg = &ancestor_segs[seg_idx as usize];
        if segment_matches(
            seg,
            &anc.type_name,
            &anc.class_names,
            &empty_states,
            anc.id.as_deref(),
        ) {
            seg_idx -= 1;
        }
    }

    seg_idx < 0
}

#[derive(Debug, Clone)]
struct CompiledRule {
    parsed: ParsedSelector,
    style: StyleRule,
}

pub struct StyleSheet {
    rules: Vec<CompiledRule>,
}

impl StyleSheet {
    pub fn create(rules: HashMap<String, StyleRule>) -> Self {
        create_style_sheet(rules)
    }

    pub fn add(&self, selector: &str, style: StyleRule) -> Self {
        let parsed = match parse_selector(selector) {
            Some(p) => p,
            None => return self.clone_rules(),
        };
        let mut new_rules = self.rules.clone();
        new_rules.push(CompiledRule { parsed, style });
        new_rules.sort_by_key(|r| r.parsed.specificity);
        StyleSheet { rules: new_rules }
    }

    pub fn add_all(&self, rules: HashMap<String, StyleRule>) -> Self {
        let mut new_rules = self.rules.clone();
        for (selector, style) in rules {
            if let Some(parsed) = parse_selector(&selector) {
                new_rules.push(CompiledRule { parsed, style });
            }
        }
        new_rules.sort_by_key(|r| r.parsed.specificity);
        StyleSheet { rules: new_rules }
    }

    pub fn resolve(
        &self,
        type_name: &str,
        class_name: Option<&str>,
        states: Option<&HashSet<String>>,
        ancestors: Option<&[String]>,
        id: Option<&str>,
    ) -> StyleRule {
        let class_names: HashSet<String> = class_name
            .map(|s| s.trim().split_whitespace().map(String::from).collect())
            .unwrap_or_default();
        let active_states = states.cloned().unwrap_or_default();
        let ancestor_info = ancestors.map(parse_ancestors).unwrap_or_default();

        let mut result = StyleRule::default();
        for rule in &self.rules {
            if selector_matches(
                &rule.parsed,
                type_name,
                &class_names,
                &active_states,
                &ancestor_info,
                id,
            ) {
                result = StyleRule::merge(&result, &rule.style);
            }
        }
        result
    }

    pub fn clone_rules(&self) -> Self {
        StyleSheet {
            rules: self.rules.clone(),
        }
    }
}

pub fn create_style_sheet(rules: HashMap<String, StyleRule>) -> StyleSheet {
    let mut compiled = Vec::new();
    for (selector, style) in rules {
        if let Some(parsed) = parse_selector(&selector) {
            compiled.push(CompiledRule { parsed, style });
        }
    }
    compiled.sort_by_key(|r| r.parsed.specificity);
    StyleSheet { rules: compiled }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_create_style_sheet() {
        let mut rules = HashMap::new();
        rules.insert(
            "Text".to_string(),
            StyleRule {
                color: Some("white".to_string()),
                ..Default::default()
            },
        );
        rules.insert(
            "Text.title".to_string(),
            StyleRule {
                bold: Some(true),
                color: Some("cyan".to_string()),
                ..Default::default()
            },
        );
        let sheet = create_style_sheet(rules);
        let result = sheet.resolve("Text", None, None, None, None);
        assert_eq!(result.color.as_deref(), Some("white"));
    }

    #[test]
    fn test_specificity() {
        let mut rules = HashMap::new();
        rules.insert(
            "Text".to_string(),
            StyleRule {
                color: Some("white".to_string()),
                ..Default::default()
            },
        );
        rules.insert(
            "Text.title".to_string(),
            StyleRule {
                color: Some("cyan".to_string()),
                ..Default::default()
            },
        );
        let sheet = create_style_sheet(rules);
        let result = sheet.resolve("Text", Some("title"), None, None, None);
        assert_eq!(result.color.as_deref(), Some("cyan"));
    }

    #[test]
    fn test_id_selector() {
        let mut rules = HashMap::new();
        rules.insert(
            "#submit".to_string(),
            StyleRule {
                color: Some("#FFFFFF".to_string()),
                ..Default::default()
            },
        );
        let sheet = create_style_sheet(rules);
        let result = sheet.resolve("Button", None, None, None, Some("submit"));
        assert_eq!(result.color.as_deref(), Some("#FFFFFF"));
    }

    #[test]
    fn test_pseudo_class() {
        let mut rules = HashMap::new();
        rules.insert(
            "Button:focus".to_string(),
            StyleRule {
                inverse: Some(true),
                ..Default::default()
            },
        );
        let sheet = create_style_sheet(rules);
        let states: HashSet<String> = ["focus".to_string()].into_iter().collect();
        let result = sheet.resolve("Button", None, Some(&states), None, None);
        assert_eq!(result.inverse, Some(true));
    }

    #[test]
    fn test_descendant_combinator() {
        let mut rules = HashMap::new();
        rules.insert(
            "Box.sidebar Text".to_string(),
            StyleRule {
                dim: Some(true),
                ..Default::default()
            },
        );
        let sheet = create_style_sheet(rules);
        let ancestors = vec!["Box.sidebar".to_string()];
        let result = sheet.resolve("Text", None, None, Some(&ancestors), None);
        assert_eq!(result.dim, Some(true));
    }

    #[test]
    fn test_add_rule() {
        let sheet = create_style_sheet(HashMap::new());
        let updated = sheet.add(
            "Button",
            StyleRule {
                bold: Some(true),
                ..Default::default()
            },
        );
        let result = updated.resolve("Button", None, None, None, None);
        assert_eq!(result.bold, Some(true));
    }
}
