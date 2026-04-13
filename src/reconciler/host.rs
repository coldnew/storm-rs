//! Reconciler host config — manages the element tree lifecycle.
//!
//! Adapted from TS `host.ts`: provides createElement, appendChild, removeChild,
//! commitUpdate, and other tree-mutation operations for the Paint-based tree.

use crate::reconciler::types::RenderNode;
use std::collections::HashMap;
use std::sync::Mutex;

const BUILTIN_TYPES: &[&str] = &["box", "text", "scroll-view", "text-input", "overlay"];

type ElementLifecycleHook = Box<dyn Fn(&str, &RenderNode) + Send + Sync>;
type ElementUpdateHook =
    Box<dyn Fn(&str, &RenderNode, &HashMap<String, serde_json::Value>) + Send + Sync>;

struct LifecycleHooks {
    on_mount: Option<ElementLifecycleHook>,
    on_unmount: Option<ElementLifecycleHook>,
    on_update: Option<ElementUpdateHook>,
}

static LIFECYCLE_HOOKS: Mutex<Option<Box<LifecycleHooks>>> = Mutex::new(None);

pub fn set_custom_element_lifecycle_hooks(
    on_mount: Option<Box<dyn Fn(&str, &RenderNode) + Send + Sync>>,
    on_unmount: Option<Box<dyn Fn(&str, &RenderNode) + Send + Sync>>,
    on_update: Option<
        Box<dyn Fn(&str, &RenderNode, &HashMap<String, serde_json::Value>) + Send + Sync>,
    >,
) {
    let mut guard = LIFECYCLE_HOOKS.lock().unwrap();
    *guard = Some(Box::new(LifecycleHooks {
        on_mount,
        on_unmount,
        on_update,
    }));
}

pub fn clear_custom_element_lifecycle_hooks() {
    let mut guard = LIFECYCLE_HOOKS.lock().unwrap();
    *guard = None;
}

fn is_custom_element(tag: &str) -> bool {
    !BUILTIN_TYPES.contains(&tag)
}

fn notify_mount_if_custom(child: &RenderNode) {
    if is_custom_element(&child.tag) {
        let guard = LIFECYCLE_HOOKS.lock().unwrap();
        if let Some(ref hooks) = *guard {
            if let Some(ref on_mount) = hooks.on_mount {
                on_mount(&child.tag, child);
            }
        }
    }
}

fn notify_unmount_if_custom(child: &RenderNode) {
    if is_custom_element(&child.tag) {
        let guard = LIFECYCLE_HOOKS.lock().unwrap();
        if let Some(ref hooks) = *guard {
            if let Some(ref on_unmount) = hooks.on_unmount {
                on_unmount(&child.tag, child);
            }
        }
    }
}

/// Host configuration for the reconciler's element tree.
pub struct HostConfig {
    next_id: u64,
}

impl HostConfig {
    pub fn new() -> Self {
        Self { next_id: 1 }
    }

    fn alloc_id(&mut self) -> u64 {
        let id = self.next_id;
        self.next_id += 1;
        id
    }

    /// Create a new element node with the given tag and props.
    pub fn create_element(
        &mut self,
        tag: &str,
        props: HashMap<String, serde_json::Value>,
    ) -> RenderNode {
        let id = self.alloc_id();
        RenderNode {
            id,
            tag: tag.to_string(),
            props,
            children: Vec::new(),
            layout: None,
            is_static: false,
        }
    }

    /// Create a text element.
    pub fn create_text_element(&mut self, text: &str) -> RenderNode {
        let id = self.alloc_id();
        let mut props = HashMap::new();
        props.insert(
            "text".to_string(),
            serde_json::Value::String(text.to_string()),
        );
        RenderNode {
            id,
            tag: "TEXT_NODE".to_string(),
            props,
            children: Vec::new(),
            layout: None,
            is_static: false,
        }
    }

    /// Append a child to a parent element.
    /// Returns the index at which the child was inserted.
    pub fn append_child(parent: &mut RenderNode, child: RenderNode) -> usize {
        let is_custom = is_custom_element(&child.tag);
        let idx = parent.children.len();
        parent.children.push(child);
        if is_custom {
            if let Some(ch) = parent.children.last() {
                notify_mount_if_custom(ch);
            }
        }
        idx
    }

    /// Remove a child from a parent element by index.
    pub fn remove_child(parent: &mut RenderNode, index: usize) -> Option<RenderNode> {
        if index >= parent.children.len() {
            return None;
        }
        let child = parent.children.remove(index);
        notify_unmount_if_custom(&child);
        Some(child)
    }

    /// Insert a child before another child at the given index.
    pub fn insert_before(parent: &mut RenderNode, child: RenderNode, before_index: usize) -> usize {
        if before_index >= parent.children.len() {
            let idx = parent.children.len();
            parent.children.push(child);
            if let Some(ch) = parent.children.last() {
                notify_mount_if_custom(ch);
            }
            idx
        } else {
            parent.children.insert(before_index, child);
            notify_mount_if_custom(&parent.children[before_index]);
            before_index
        }
    }

    /// Remove all children from a parent.
    pub fn clear_children(parent: &mut RenderNode) {
        for child in &parent.children {
            notify_unmount_if_custom(child);
        }
        parent.children.clear();
    }

    /// Compute the diff between old and new props.
    pub fn diff_props(
        old_props: &HashMap<String, serde_json::Value>,
        new_props: &HashMap<String, serde_json::Value>,
    ) -> HashMap<String, Option<serde_json::Value>> {
        let mut changed: HashMap<String, Option<serde_json::Value>> = HashMap::new();

        for (key, value) in new_props {
            if key == "children" {
                continue;
            }
            if old_props.get(key) != Some(value) {
                changed.insert(key.clone(), Some(value.clone()));
            }
        }

        for key in old_props.keys() {
            if key == "children" {
                continue;
            }
            if !new_props.contains_key(key) {
                changed.insert(key.clone(), None);
            }
        }

        changed
    }

    /// Commit an update to an element by replacing its props.
    pub fn commit_update(instance: &mut RenderNode, new_props: HashMap<String, serde_json::Value>) {
        let is_custom = is_custom_element(&instance.tag);
        if is_custom {
            let guard = LIFECYCLE_HOOKS.lock().unwrap();
            if let Some(ref hooks) = *guard {
                if let Some(ref on_update) = hooks.on_update {
                    on_update(&instance.tag, instance, &new_props);
                }
            }
        }
        instance.props = new_props;
        instance.is_static = false;
    }

    /// Commit a text update to a text element.
    pub fn commit_text_update(instance: &mut RenderNode, new_text: &str) {
        instance.props.insert(
            "text".to_string(),
            serde_json::Value::String(new_text.to_string()),
        );
    }

    /// Known layout property keys for detecting layout changes.
    pub const LAYOUT_KEYS: &[&str] = &[
        "width",
        "height",
        "flex",
        "flexGrow",
        "flexShrink",
        "flexBasis",
        "flexDirection",
        "flexWrap",
        "padding",
        "paddingTop",
        "paddingBottom",
        "paddingLeft",
        "paddingRight",
        "paddingX",
        "paddingY",
        "margin",
        "marginTop",
        "marginBottom",
        "marginLeft",
        "marginRight",
        "marginX",
        "marginY",
        "gap",
        "columnGap",
        "rowGap",
        "alignItems",
        "alignSelf",
        "justifyContent",
        "overflow",
        "overflowX",
        "overflowY",
        "display",
        "position",
        "minWidth",
        "minHeight",
        "maxWidth",
        "maxHeight",
        "borderStyle",
        "borderTop",
        "borderBottom",
        "borderLeft",
        "borderRight",
        "top",
        "left",
        "right",
        "bottom",
        "aspectRatio",
        "order",
    ];

    /// Check if any layout-relevant props changed.
    pub fn has_layout_changes(
        old_props: &HashMap<String, serde_json::Value>,
        new_props: &HashMap<String, serde_json::Value>,
    ) -> bool {
        for &key in Self::LAYOUT_KEYS {
            if old_props.get(key) != new_props.get(key) {
                return true;
            }
        }
        false
    }
}

impl Default for HostConfig {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_create_element() {
        let mut host = HostConfig::new();
        let el = host.create_element("box", HashMap::new());
        assert_eq!(el.tag, "box");
        assert_eq!(el.id, 1);
    }

    #[test]
    fn test_append_remove_child() {
        let mut host = HostConfig::new();
        let mut parent = host.create_element("box", HashMap::new());
        let child = host.create_element("text", HashMap::new());
        let idx = HostConfig::append_child(&mut parent, child);
        assert_eq!(idx, 0);
        assert_eq!(parent.children.len(), 1);

        let removed = HostConfig::remove_child(&mut parent, 0);
        assert!(removed.is_some());
        assert_eq!(parent.children.len(), 0);
    }

    #[test]
    fn test_insert_before() {
        let mut host = HostConfig::new();
        let mut parent = host.create_element("box", HashMap::new());
        let child1 = host.create_element("text", HashMap::new());
        let child2 = host.create_element("text", HashMap::new());
        HostConfig::append_child(&mut parent, child1);
        let child2_tag = child2.tag.clone();
        HostConfig::insert_before(&mut parent, child2, 0);
        assert_eq!(parent.children.len(), 2);
        assert_eq!(parent.children[0].tag, child2_tag);
    }

    #[test]
    fn test_clear_children() {
        let mut host = HostConfig::new();
        let mut parent = host.create_element("box", HashMap::new());
        let child = host.create_element("text", HashMap::new());
        HostConfig::append_child(&mut parent, child);
        assert_eq!(parent.children.len(), 1);
        HostConfig::clear_children(&mut parent);
        assert_eq!(parent.children.len(), 0);
    }

    #[test]
    fn test_diff_props() {
        let mut old = HashMap::new();
        old.insert("color".to_string(), serde_json::json!("red"));
        old.insert("size".to_string(), serde_json::json!(10));

        let mut new = HashMap::new();
        new.insert("color".to_string(), serde_json::json!("blue"));
        new.insert("bold".to_string(), serde_json::json!(true));

        let diff = HostConfig::diff_props(&old, &new);
        assert_eq!(diff.get("color"), Some(&Some(serde_json::json!("blue"))));
        assert_eq!(diff.get("size"), Some(&None));
        assert_eq!(diff.get("bold"), Some(&Some(serde_json::json!(true))));
    }

    #[test]
    fn test_commit_update() {
        let mut host = HostConfig::new();
        let mut el = host.create_element("box", HashMap::new());
        let new_props = {
            let mut p = HashMap::new();
            p.insert("color".to_string(), serde_json::json!("blue"));
            p
        };
        HostConfig::commit_update(&mut el, new_props);
        assert_eq!(el.props.get("color"), Some(&serde_json::json!("blue")));
    }

    #[test]
    fn test_commit_text_update() {
        let mut host = HostConfig::new();
        let mut el = host.create_text_element("hello");
        HostConfig::commit_text_update(&mut el, "world");
        assert_eq!(
            el.props.get("text"),
            Some(&serde_json::Value::String("world".to_string()))
        );
    }

    #[test]
    fn test_has_layout_changes() {
        let mut old = HashMap::new();
        old.insert("width".to_string(), serde_json::json!(80));
        old.insert("color".to_string(), serde_json::json!("red"));

        let mut new_same = HashMap::new();
        new_same.insert("width".to_string(), serde_json::json!(80));
        new_same.insert("color".to_string(), serde_json::json!("blue"));

        let mut new_diff = HashMap::new();
        new_diff.insert("width".to_string(), serde_json::json!(120));
        new_diff.insert("color".to_string(), serde_json::json!("blue"));

        assert!(!HostConfig::has_layout_changes(&old, &new_same));
        assert!(HostConfig::has_layout_changes(&old, &new_diff));
    }

    #[test]
    fn test_is_custom_element() {
        assert!(!is_custom_element("box"));
        assert!(!is_custom_element("text"));
        assert!(is_custom_element("my-widget"));
    }
}
