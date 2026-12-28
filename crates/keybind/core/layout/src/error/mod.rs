use core::fmt;
use domain_driven_design_application::layer::{DomainLayer, Layer};
use domain_driven_design_application::value_object::ValueObject;
use keybind_core_key::letter::error::LetterError;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Copy)]
pub enum GridLayoutError {
    LetterCount { letter_count: usize },
    Letter { error: LetterError },
}

impl Layer for GridLayoutError {
    type Layer = DomainLayer;
}

impl ValueObject for GridLayoutError {}

impl From<usize> for GridLayoutError {
    fn from(letter_count: usize) -> Self {
        Self::LetterCount { letter_count }
    }
}

impl From<LetterError> for GridLayoutError {
    fn from(error: LetterError) -> Self {
        Self::Letter { error }
    }
}

impl fmt::Display for GridLayoutError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::LetterCount { letter_count } => write!(
                formatter,
                "a layout has a letter for each of its twelve cells and not {letter_count}"
            ),
            Self::Letter { error } => write!(formatter, "{error}"),
        }
    }
}

impl core::error::Error for GridLayoutError {}

#[cfg(test)]
mod tests {
    use super::*;
    use alloc::string::ToString;

    #[test]
    fn the_error_names_the_count_of_the_letters_or_the_character() {
        let errors = [
            GridLayoutError::from(11),
            GridLayoutError::from(LetterError::from('1')),
        ];

        let texts = errors.map(|error| error.to_string());

        let expectation = [
            "a layout has a letter for each of its twelve cells and not 11",
            "the character '1' is no letter from A to Z",
        ];
        assert_eq!(texts, expectation);
    }
}
