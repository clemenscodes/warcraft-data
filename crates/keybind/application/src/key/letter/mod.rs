pub mod error;

use domain_driven_design_application::layer::{ApplicationLayer, Layer};
use error::LetterError;
use std::fmt;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Copy)]
pub struct Letter {
    content: keybind_core_key::letter::Letter,
}

impl Layer for Letter {
    type Layer = ApplicationLayer;
}

impl From<keybind_core_key::letter::Letter> for Letter {
    fn from(content: keybind_core_key::letter::Letter) -> Self {
        Self { content }
    }
}

impl From<Letter> for keybind_core_key::letter::Letter {
    fn from(letter: Letter) -> Self {
        letter.content
    }
}

impl TryFrom<char> for Letter {
    type Error = LetterError;

    fn try_from(character: char) -> Result<Self, Self::Error> {
        let letter = keybind_core_key::letter::Letter::try_from(character);
        letter.map(Self::from).map_err(LetterError::from)
    }
}

impl Letter {
    pub fn character(&self) -> char {
        self.content.character()
    }
}

impl fmt::Display for Letter {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(formatter, "{}", self.content)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_letter_is_in_upper_case() {
        let character = 'q';

        let letter = Letter::try_from(character).unwrap();

        assert_eq!(letter.character(), 'Q');
        assert_eq!(letter.to_string(), "Q");
    }

    #[test]
    fn a_character_beside_the_alphabet_is_an_error() {
        let character = '1';

        let error = Letter::try_from(character).unwrap_err();

        assert_eq!(
            error.to_string(),
            "the character '1' is no letter from A to Z"
        );
    }
}
