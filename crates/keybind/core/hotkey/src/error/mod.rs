use crate::level_tokens::LevelTokensError;
use alloc::string::String;
use core::fmt;
use domain_driven_design_application::layer::{DomainLayer, Layer};
use domain_driven_design_application::value_object::ValueObject;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum HotkeyError {
    Text { text: String },
    LevelTokens { error: LevelTokensError },
}

impl Layer for HotkeyError {
    type Layer = DomainLayer;
}

impl ValueObject for HotkeyError {}

impl From<&str> for HotkeyError {
    fn from(text: &str) -> Self {
        let text = String::from(text);
        Self::Text { text }
    }
}

impl From<LevelTokensError> for HotkeyError {
    fn from(error: LevelTokensError) -> Self {
        Self::LevelTokens { error }
    }
}

impl fmt::Display for HotkeyError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Text { text } => write!(formatter, "`{text}` names no hotkey"),
            Self::LevelTokens { error } => write!(formatter, "{error}"),
        }
    }
}

impl core::error::Error for HotkeyError {}

#[cfg(test)]
mod tests {
    use super::*;
    use alloc::string::ToString;

    #[test]
    fn the_error_of_a_text_names_the_text() {
        let error = HotkeyError::from("Escape");

        let text = error.to_string();

        assert_eq!(text, "`Escape` names no hotkey");
    }

    #[test]
    fn the_error_of_the_levels_reads_as_that_error() {
        let level_tokens_error = LevelTokensError::from(5);
        let error = HotkeyError::from(level_tokens_error.clone());

        let text = error.to_string();

        assert_eq!(text, level_tokens_error.to_string());
    }
}
