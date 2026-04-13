//! Tree-sitter tokenizer interface and language mappings.

use once_cell::sync::Lazy;
use std::collections::{HashMap, HashSet};

/// Semantic token type.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum TokenType {
    Keyword,
    String,
    Comment,
    Number,
    Operator,
    Function,
    Type,
    Variable,
    Tag,
    Attribute,
    Punctuation,
    Plain,
}

/// A single token from tree-sitter parsing.
#[derive(Debug, Clone)]
pub struct TreeSitterToken {
    pub token_type: TokenType,
    pub text: String,
    pub start_index: usize,
    pub end_index: usize,
}

/// Trait for tree-sitter tokenizers.
pub trait TreeSitterTokenizer: Send + Sync {
    fn tokenize(&self, code: &str, language: &str) -> Vec<TreeSitterToken>;
    fn is_language_available(&self, language: &str) -> bool;
}

static LANGUAGE_MAP: Lazy<HashMap<&'static str, &'static str>> = Lazy::new(|| {
    let mut m = HashMap::new();
    m.insert("javascript", "javascript");
    m.insert("js", "javascript");
    m.insert("jsx", "javascript");
    m.insert("typescript", "typescript");
    m.insert("ts", "typescript");
    m.insert("tsx", "typescript");
    m.insert("python", "python");
    m.insert("py", "python");
    m.insert("rust", "rust");
    m.insert("rs", "rust");
    m.insert("go", "go");
    m.insert("golang", "go");
    m.insert("c", "c");
    m.insert("cpp", "cpp");
    m.insert("c++", "cpp");
    m.insert("java", "java");
    m.insert("ruby", "ruby");
    m.insert("rb", "ruby");
    m.insert("html", "html");
    m.insert("css", "css");
    m.insert("json", "json");
    m.insert("bash", "bash");
    m.insert("sh", "bash");
    m.insert("shell", "bash");
    m.insert("lua", "lua");
    m.insert("kotlin", "kotlin");
    m.insert("kt", "kotlin");
    m.insert("swift", "swift");
    m.insert("scala", "scala");
    m.insert("haskell", "haskell");
    m.insert("hs", "haskell");
    m.insert("elixir", "elixir");
    m.insert("ex", "elixir");
    m.insert("php", "php");
    m.insert("r", "r");
    m.insert("sql", "sql");
    m.insert("yaml", "yaml");
    m.insert("yml", "yaml");
    m.insert("toml", "toml");
    m.insert("zig", "zig");
    m.insert("dart", "dart");
    m.insert("ocaml", "ocaml");
    m.insert("ml", "ocaml");
    m
});

static KEYWORD_NODE_TYPES: Lazy<HashSet<&'static str>> = Lazy::new(|| {
    let mut s = HashSet::new();
    for kw in [
        "if",
        "else",
        "for",
        "while",
        "return",
        "function",
        "class",
        "const",
        "let",
        "var",
        "import",
        "export",
        "from",
        "async",
        "await",
        "try",
        "catch",
        "throw",
        "new",
        "delete",
        "typeof",
        "instanceof",
        "in",
        "of",
        "switch",
        "case",
        "break",
        "continue",
        "default",
        "do",
        "yield",
        "with",
        "debugger",
        "void",
        "enum",
        "implements",
        "interface",
        "package",
        "private",
        "protected",
        "public",
        "static",
        "super",
        "this",
        "true",
        "false",
        "null",
        "undefined",
        "def",
        "elif",
        "except",
        "finally",
        "lambda",
        "pass",
        "raise",
        "fn",
        "impl",
        "mod",
        "pub",
        "use",
        "mut",
        "ref",
        "struct",
        "trait",
        "match",
        "loop",
        "move",
        "where",
        "type",
        "as",
    ] {
        s.insert(kw);
    }
    s
});

static OPERATOR_LITERALS: Lazy<HashSet<&'static str>> = Lazy::new(|| {
    let mut s = HashSet::new();
    for op in [
        "+", "-", "*", "/", "%", "=", "==", "===", "!=", "!==", "<", ">", "<=", ">=", "&&", "||",
        "!", "&", "|", "^", "~", "<<", ">>", ">>>", "?", ":", "=>", "->", "...", "..", "+=", "-=",
        "*=", "/=", "%=",
    ] {
        s.insert(op);
    }
    s
});

static PUNCTUATION_LITERALS: Lazy<HashSet<&'static str>> = Lazy::new(|| {
    let mut s = HashSet::new();
    for p in ["{", "}", "(", ")", "[", "]", ";", ",", "."] {
        s.insert(p);
    }
    s
});

/// Map a language alias to its canonical name.
pub fn map_language(name: &str) -> Option<&'static str> {
    LANGUAGE_MAP.get(name.to_lowercase().as_str()).copied()
}

/// Classify a node type string into a semantic token type.
pub fn classify_node_type(node_type: &str) -> TokenType {
    if node_type == "comment" || node_type == "line_comment" || node_type == "block_comment" {
        return TokenType::Comment;
    }
    if node_type == "string"
        || node_type == "string_literal"
        || node_type == "template_string"
        || node_type == "raw_string_literal"
        || node_type == "string_content"
        || node_type == "escape_sequence"
    {
        return TokenType::String;
    }
    if node_type == "number"
        || node_type == "integer"
        || node_type == "float"
        || node_type == "integer_literal"
        || node_type == "float_literal"
    {
        return TokenType::Number;
    }
    if node_type.contains("keyword") || KEYWORD_NODE_TYPES.contains(node_type) {
        return TokenType::Keyword;
    }
    if node_type == "type_identifier"
        || node_type == "predefined_type"
        || node_type == "builtin_type"
    {
        return TokenType::Type;
    }
    if node_type == "property_identifier" || node_type == "field_identifier" {
        return TokenType::Variable;
    }
    if node_type == "tag_name"
        || node_type == "jsx_opening_element"
        || node_type == "jsx_closing_element"
    {
        return TokenType::Tag;
    }
    if node_type == "attribute_name" {
        return TokenType::Attribute;
    }
    if OPERATOR_LITERALS.contains(node_type) {
        return TokenType::Operator;
    }
    if PUNCTUATION_LITERALS.contains(node_type) {
        return TokenType::Punctuation;
    }
    TokenType::Plain
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_map_language() {
        assert_eq!(map_language("js"), Some("javascript"));
        assert_eq!(map_language("rs"), Some("rust"));
        assert_eq!(map_language("unknown"), None);
    }

    #[test]
    fn test_classify_node_type() {
        assert_eq!(classify_node_type("comment"), TokenType::Comment);
        assert_eq!(classify_node_type("string"), TokenType::String);
        assert_eq!(classify_node_type("number"), TokenType::Number);
        assert_eq!(classify_node_type("if"), TokenType::Keyword);
        assert_eq!(classify_node_type("type_identifier"), TokenType::Type);
        assert_eq!(classify_node_type("+"), TokenType::Operator);
        assert_eq!(classify_node_type("{"), TokenType::Punctuation);
        assert_eq!(classify_node_type("identifier"), TokenType::Plain);
    }
}
