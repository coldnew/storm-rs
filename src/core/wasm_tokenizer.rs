//! WASM tokenizer stub (real WASM requires wasm-bindgen).

/// Tree-sitter token.
#[derive(Debug, Clone)]
pub struct TreeSitterToken {
    pub kind: String,
    pub start: usize,
    pub end: usize,
}

/// Tree-sitter tokenizer (stub).
pub struct TreeSitterTokenizer {
    pub language: String,
}

impl TreeSitterTokenizer {
    pub fn new(language: &str) -> Self {
        Self {
            language: language.to_string(),
        }
    }

    pub fn tokenize(&self, source: &str) -> Vec<TreeSitterToken> {
        let mut tokens = Vec::new();
        let mut pos = 0;
        for ch in source.chars() {
            tokens.push(TreeSitterToken {
                kind: if ch.is_alphanumeric() {
                    "ident_part".to_string()
                } else {
                    "punct".to_string()
                },
                start: pos,
                end: pos + ch.len_utf8(),
            });
            pos += ch.len_utf8();
        }
        tokens
    }
}

static mut WASM_ENABLED: bool = false;

/// Enable or disable WASM tokenizer.
pub fn enable_tree_sitter(enabled: bool) {
    unsafe {
        WASM_ENABLED = enabled;
    }
}

/// Check if WASM tokenizer is enabled.
pub fn get_tree_sitter() -> bool {
    unsafe { WASM_ENABLED }
}
