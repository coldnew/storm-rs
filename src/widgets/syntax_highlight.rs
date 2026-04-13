//! Syntax highlight widget.

/// Supported syntax languages.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SyntaxLanguage {
    Rust,
    TypeScript,
    Json,
    Plain,
}

/// Syntax highlighting widget (lightweight keyword highlighter).
pub struct SyntaxHighlight {
    pub code: String,
    pub language: SyntaxLanguage,
}

impl SyntaxHighlight {
    pub fn new(code: &str, language: SyntaxLanguage) -> Self {
        Self {
            code: code.to_string(),
            language,
        }
    }

    pub fn render(&self) -> String {
        match self.language {
            SyntaxLanguage::Rust => {
                highlight_keywords(&self.code, &["fn", "let", "pub", "struct", "impl"])
            }
            SyntaxLanguage::TypeScript => highlight_keywords(
                &self.code,
                &["function", "const", "let", "type", "interface"],
            ),
            SyntaxLanguage::Json => highlight_keywords(&self.code, &["true", "false", "null"]),
            SyntaxLanguage::Plain => self.code.clone(),
        }
    }
}

fn highlight_keywords(code: &str, keywords: &[&str]) -> String {
    let mut out = code.to_string();
    for kw in keywords {
        let colored = format!("\x1b[38;5;81m{}\x1b[0m", kw);
        out = out.replace(kw, &colored);
    }
    out
}
