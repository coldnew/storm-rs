//! Spacing token system for consistent layout.

/// Spacing scale tokens.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SpacingToken {
    None,
    Xs,
    Sm,
    Md,
    Lg,
    Xl,
}

impl SpacingToken {
    /// Get the numeric value for this spacing token.
    pub fn value(self) -> usize {
        match self {
            SpacingToken::None => 0,
            SpacingToken::Xs => 1,
            SpacingToken::Sm => 1,
            SpacingToken::Md => 2,
            SpacingToken::Lg => 3,
            SpacingToken::Xl => 4,
        }
    }

    /// Parse a spacing token from a string name.
    pub fn from_name(name: &str) -> Option<Self> {
        match name {
            "none" => Some(SpacingToken::None),
            "xs" => Some(SpacingToken::Xs),
            "sm" => Some(SpacingToken::Sm),
            "md" => Some(SpacingToken::Md),
            "lg" => Some(SpacingToken::Lg),
            "xl" => Some(SpacingToken::Xl),
            _ => None,
        }
    }

    /// Get all token names.
    pub fn all_names() -> &'static [&'static str] {
        &["none", "xs", "sm", "md", "lg", "xl"]
    }
}

/// Map a spacing token value to a number of characters/spaces for rendering.
pub fn spacing_to_chars(token: SpacingToken) -> String {
    " ".repeat(token.value())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_spacing_values() {
        assert_eq!(SpacingToken::None.value(), 0);
        assert_eq!(SpacingToken::Xs.value(), 1);
        assert_eq!(SpacingToken::Sm.value(), 1);
        assert_eq!(SpacingToken::Md.value(), 2);
        assert_eq!(SpacingToken::Lg.value(), 3);
        assert_eq!(SpacingToken::Xl.value(), 4);
    }

    #[test]
    fn test_spacing_from_name() {
        assert_eq!(SpacingToken::from_name("md"), Some(SpacingToken::Md));
        assert_eq!(SpacingToken::from_name("invalid"), None);
    }

    #[test]
    fn test_spacing_to_chars() {
        assert_eq!(spacing_to_chars(SpacingToken::Md), "  ");
        assert_eq!(spacing_to_chars(SpacingToken::None), "");
    }
}
