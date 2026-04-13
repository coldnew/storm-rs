//! Syntax highlighting utilities (regex-based).

use once_cell::sync::Lazy;
use regex::Regex;
use std::collections::HashMap;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SyntaxToken {
    Keyword,
    String,
    Comment,
    Number,
    Operator,
    Function,
    Type,
    Punctuation,
    Plain,
}

static KEYWORD_RE: Lazy<Regex> = Lazy::new(|| {
    Regex::new(r"(?i)\b(if|else|for|while|return|function|class|const|let|var|import|export|from|async|await|try|catch|throw|new|delete|typeof|instanceof|switch|case|break|continue|default|do|yield|fn|impl|mod|pub|use|mut|struct|trait|match|loop|move|where|type|as|def|elif|except|finally|lambda|pass|raise)\b").unwrap()
});

static STRING_RE: Lazy<Regex> = Lazy::new(|| Regex::new(r#"(["'`])(?:(?!\1).|\\\1)*\1"#).unwrap());

static COMMENT_RE: Lazy<Regex> = Lazy::new(|| Regex::new(r"(//.*$|/\*[\s\S]*?\*/|#.*$)").unwrap());

static NUMBER_RE: Lazy<Regex> = Lazy::new(|| Regex::new(r"\b\d+(\.\d+)?\b").unwrap());

static OPERATOR_RE: Lazy<Regex> = Lazy::new(|| Regex::new(r"[+\-*/%=<>!&|^~?:]+").unwrap());

static PUNCTUATION_RE: Lazy<Regex> = Lazy::new(|| Regex::new(r"[{}\(\)\[\];,.").unwrap());

#[derive(Debug, Clone)]
struct Span {
    start: usize,
    end: usize,
    token_type: SyntaxToken,
}

pub fn highlight_line(line: &str) -> Vec<(SyntaxToken, String)> {
    let mut spans: Vec<Span> = Vec::new();

    for m in COMMENT_RE.find_iter(line) {
        spans.push(Span {
            start: m.start(),
            end: m.end(),
            token_type: SyntaxToken::Comment,
        });
    }
    for m in STRING_RE.find_iter(line) {
        spans.push(Span {
            start: m.start(),
            end: m.end(),
            token_type: SyntaxToken::String,
        });
    }
    for m in NUMBER_RE.find_iter(line) {
        spans.push(Span {
            start: m.start(),
            end: m.end(),
            token_type: SyntaxToken::Number,
        });
    }
    for m in KEYWORD_RE.find_iter(line) {
        spans.push(Span {
            start: m.start(),
            end: m.end(),
            token_type: SyntaxToken::Keyword,
        });
    }
    for m in OPERATOR_RE.find_iter(line) {
        spans.push(Span {
            start: m.start(),
            end: m.end(),
            token_type: SyntaxToken::Operator,
        });
    }
    for m in PUNCTUATION_RE.find_iter(line) {
        spans.push(Span {
            start: m.start(),
            end: m.end(),
            token_type: SyntaxToken::Punctuation,
        });
    }

    spans.sort_by_key(|s| (s.start, s.end));

    let mut result: Vec<(SyntaxToken, String)> = Vec::new();
    let mut pos = 0;

    for span in &spans {
        if span.start > pos {
            result.push((SyntaxToken::Plain, line[pos..span.start].to_string()));
        }
        if span.start >= pos {
            result.push((
                span.token_type.clone(),
                line[span.start..span.end.min(line.len())].to_string(),
            ));
            pos = span.end.max(pos);
        }
    }

    if pos < line.len() {
        result.push((SyntaxToken::Plain, line[pos..].to_string()));
    }

    result
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_highlight_keyword() {
        let tokens = highlight_line("if x then");
        let has_keyword = tokens
            .iter()
            .any(|(t, s)| *t == SyntaxToken::Keyword && s == "if");
        assert!(has_keyword);
    }

    #[test]
    fn test_highlight_string() {
        let tokens = highlight_line(r#"let s = "hello""#);
        let has_string = tokens
            .iter()
            .any(|(t, s)| *t == SyntaxToken::String && s.contains("hello"));
        assert!(has_string);
    }

    #[test]
    fn test_highlight_number() {
        let tokens = highlight_line("let x = 42");
        let has_number = tokens
            .iter()
            .any(|(t, s)| *t == SyntaxToken::Number && s == "42");
        assert!(has_number);
    }

    #[test]
    fn test_highlight_plain() {
        let tokens = highlight_line("hello world");
        assert!(!tokens.is_empty());
        assert_eq!(tokens[0].0, SyntaxToken::Plain);
    }
}
