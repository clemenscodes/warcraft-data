use crate::token::HotkeyTokenError;
use core::fmt;
use domain_driven_design_application::layer::{DomainLayer, Layer};
use domain_driven_design_application::value_object::ValueObject;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum LevelTokensError {
    TokenCount { token_count: usize },
    Token { error: HotkeyTokenError },
}

impl Layer for LevelTokensError {
    type Layer = DomainLayer;
}

impl ValueObject for LevelTokensError {}

impl From<usize> for LevelTokensError {
    fn from(token_count: usize) -> Self {
        Self::TokenCount { token_count }
    }
}

impl From<HotkeyTokenError> for LevelTokensError {
    fn from(error: HotkeyTokenError) -> Self {
        Self::Token { error }
    }
}

impl fmt::Display for LevelTokensError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::TokenCount { token_count } => write!(
                formatter,
                "a hotkey has a token for each of up to four levels and not {token_count}"
            ),
            Self::Token { error } => write!(formatter, "{error}"),
        }
    }
}

impl core::error::Error for LevelTokensError {}

#[cfg(test)]
mod tests {
    use super::*;
    use alloc::string::ToString;

    #[test]
    fn the_error_of_the_count_names_the_count() {
        let error = LevelTokensError::from(5);

        let text = error.to_string();

        let expectation = "a hotkey has a token for each of up to four levels and not 5";
        assert_eq!(text, expectation);
    }

    #[test]
    fn the_error_of_a_token_reads_as_that_error() {
        let token_error = HotkeyTokenError::from("F5");
        let error = LevelTokensError::from(token_error.clone());

        let text = error.to_string();

        assert_eq!(text, token_error.to_string());
    }
}
