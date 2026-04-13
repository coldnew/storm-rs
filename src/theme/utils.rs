//! Theme utility functions: deep merge, plain object checks.

use serde_json::Value;

/// Check if a serde_json::Value is a plain object (JSON object, not array/null).
pub fn is_plain_object(value: &Value) -> bool {
    value.is_object()
}

/// Deep merge two serde_json::Value objects.
///
/// For each key in `overrides`:
/// - If both base and override values are objects, recurse.
/// - Otherwise, the override value wins.
///
/// Keys like `__proto__`, `constructor`, and `prototype` are skipped
/// for prototype pollution protection (mirroring the TS implementation).
pub fn deep_merge(base: &Value, overrides: &Value) -> Value {
    match (base, overrides) {
        (Value::Object(base_map), Value::Object(over_map)) => {
            let mut result = base_map.clone();
            for (key, over_val) in over_map {
                if key == "__proto__" || key == "constructor" || key == "prototype" {
                    continue;
                }
                if let Some(base_val) = result.get(key) {
                    result.insert(key.clone(), deep_merge(base_val, over_val));
                } else {
                    result.insert(key.clone(), over_val.clone());
                }
            }
            Value::Object(result)
        }
        _ => overrides.clone(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn test_is_plain_object() {
        assert!(is_plain_object(&json!({"a": 1})));
        assert!(!is_plain_object(&json!([1, 2])));
        assert!(!is_plain_object(&json!("hello")));
        assert!(!is_plain_object(&json!(null)));
    }

    #[test]
    fn test_deep_merge_flat() {
        let base = json!({"a": 1, "b": 2});
        let over = json!({"b": 3, "c": 4});
        let result = deep_merge(&base, &over);
        assert_eq!(result["a"], 1);
        assert_eq!(result["b"], 3);
        assert_eq!(result["c"], 4);
    }

    #[test]
    fn test_deep_merge_nested() {
        let base = json!({"a": {"x": 1, "y": 2}});
        let over = json!({"a": {"y": 3, "z": 4}});
        let result = deep_merge(&base, &over);
        assert_eq!(result["a"]["x"], 1);
        assert_eq!(result["a"]["y"], 3);
        assert_eq!(result["a"]["z"], 4);
    }

    #[test]
    fn test_deep_merge_skips_proto() {
        let base = json!({"a": 1});
        let over = json!({"__proto__": {"polluted": true}, "a": 2});
        let result = deep_merge(&base, &over);
        assert!(!result.get("__proto__").is_some());
        assert_eq!(result["a"], 2);
    }
}
