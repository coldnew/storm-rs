//! Persistent state hook - state that persists across sessions.

use std::collections::HashMap;
use std::fs;
use std::path::PathBuf;

/// Persistent state hook for file-backed state.
pub struct PersistentStateHook {
    storage_dir: Option<PathBuf>,
    cache: HashMap<String, String>,
}

impl PersistentStateHook {
    pub fn new(storage_dir: Option<PathBuf>) -> Self {
        Self {
            storage_dir,
            cache: HashMap::new(),
        }
    }

    pub fn get(&self, key: &str) -> Option<String> {
        self.cache.get(key).cloned()
    }

    pub fn set(&mut self, key: &str, value: &str) {
        self.cache.insert(key.to_string(), value.to_string());

        if let Some(ref dir) = self.storage_dir {
            let path = dir.join(format!("{}.json", key));
            let _ = fs::write(path, value);
        }
    }

    pub fn remove(&mut self, key: &str) {
        self.cache.remove(key);
        if let Some(ref dir) = self.storage_dir {
            let path = dir.join(format!("{}.json", key));
            let _ = fs::remove_file(path);
        }
    }

    pub fn clear(&mut self) {
        self.cache.clear();
    }

    pub fn keys(&self) -> Vec<&str> {
        self.cache.keys().map(|k| k.as_str()).collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_persistent_state() {
        let mut hook = PersistentStateHook::new(None);
        hook.set("theme", "dark");
        assert_eq!(hook.get("theme"), Some("dark".to_string()));

        hook.remove("theme");
        assert_eq!(hook.get("theme"), None);
    }
}
