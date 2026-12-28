use domain_driven_design_application::layer::{InfrastructureLayer, Layer};
use std::fmt;

#[derive(Debug)]
pub struct DocumentError {
    error: serde_json::Error,
}

impl Layer for DocumentError {
    type Layer = InfrastructureLayer;
}

impl From<serde_json::Error> for DocumentError {
    fn from(error: serde_json::Error) -> Self {
        Self { error }
    }
}

impl fmt::Display for DocumentError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            formatter,
            "the document of the game data is broken: {}",
            self.error
        )
    }
}

impl core::error::Error for DocumentError {
    fn source(&self) -> Option<&(dyn core::error::Error + 'static)> {
        Some(&self.error)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use core::error::Error;

    #[test]
    fn a_document_error_states_the_line_that_is_broken() {
        let outcome: Result<u8, serde_json::Error> = serde_json::from_str("\nx");
        let error = outcome.unwrap_err();

        let document_error = DocumentError::from(error);

        let text = document_error.to_string();
        let expectation = "the document of the game data is broken: expected value at line 2 column 1";
        assert_eq!(text, expectation);
        assert!(document_error.source().is_some());
    }
}
