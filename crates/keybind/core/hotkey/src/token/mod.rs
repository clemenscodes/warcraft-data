mod error;

use crate::virtual_key::VirtualKey;
use core::fmt;
use core::str::FromStr;
use domain_driven_design_application::layer::{DomainLayer, Layer};
use domain_driven_design_application::value_object::ValueObject;
pub use error::HotkeyTokenError;
use keybind_core_key::KeyCode;
use keybind_core_key::letter::Letter;
use keybind_core_key::mouse::MouseButton;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Copy)]
pub enum HotkeyToken {
    Letter { letter: Letter },
    EscapeKey,
    MouseButton { mouse_button: MouseButton },
}

impl Layer for HotkeyToken {
    type Layer = DomainLayer;
}

impl ValueObject for HotkeyToken {}

impl HotkeyToken {
    pub fn maybe_letter(&self) -> Option<Letter> {
        match self {
            Self::Letter { letter } => Some(*letter),
            Self::EscapeKey | Self::MouseButton { .. } => None,
        }
    }
}

impl From<Letter> for HotkeyToken {
    fn from(letter: Letter) -> Self {
        Self::Letter { letter }
    }
}

impl From<MouseButton> for HotkeyToken {
    fn from(mouse_button: MouseButton) -> Self {
        Self::MouseButton { mouse_button }
    }
}

impl From<HotkeyToken> for KeyCode {
    fn from(token: HotkeyToken) -> Self {
        match token {
            HotkeyToken::Letter { letter } => Self::from(letter),
            HotkeyToken::EscapeKey => Self::EscapeKey,
            HotkeyToken::MouseButton { mouse_button } => Self::from(mouse_button),
        }
    }
}

impl TryFrom<KeyCode> for HotkeyToken {
    type Error = HotkeyTokenError;

    fn try_from(key_code: KeyCode) -> Result<Self, Self::Error> {
        if let KeyCode::Letter { letter } = key_code {
            return Ok(Self::from(letter));
        }
        let virtual_key = VirtualKey::from(key_code);
        virtual_key
            .maybe_token()
            .ok_or(HotkeyTokenError::from(key_code))
    }
}

impl FromStr for HotkeyToken {
    type Err = HotkeyTokenError;

    fn from_str(text: &str) -> Result<Self, Self::Err> {
        let token_text = text.trim();
        if let Ok(character) = token_text.parse::<char>()
            && let Ok(letter) = Letter::try_from(character)
        {
            return Ok(Self::from(letter));
        }
        if let Ok(code) = token_text.parse::<u32>()
            && let Some(token) = VirtualKey::from(code).maybe_token()
        {
            return Ok(token);
        }
        Err(HotkeyTokenError::from(token_text))
    }
}

impl fmt::Display for HotkeyToken {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        let key_code = KeyCode::from(*self);
        write!(formatter, "{key_code}")
    }
}

#[cfg(test)]
pub(crate) mod tests {
    use super::*;
    use alloc::string::ToString;

    pub(crate) mod fixture {
        use crate::token::HotkeyToken;
        use keybind_core_key::letter::Letter;
        use keybind_core_key::mouse::MouseButton;

        pub(crate) fn token_factory() -> [HotkeyToken; 4] {
            let letter = Letter::try_from('Q').unwrap();
            [
                HotkeyToken::from(letter),
                HotkeyToken::EscapeKey,
                HotkeyToken::from(MouseButton::ForwardButton),
                HotkeyToken::from(MouseButton::BackButton),
            ]
        }
    }

    #[test]
    fn every_token_is_made_of_its_key_code() {
        let tokens = fixture::token_factory();

        let key_codes = tokens.map(KeyCode::from);

        assert_eq!(key_codes.map(HotkeyToken::try_from), tokens.map(Ok));
    }

    #[test]
    fn a_key_code_of_no_token_is_an_error() {
        let key_code = KeyCode::SpaceKey;

        let token = HotkeyToken::try_from(key_code);

        assert_eq!(token, Err(HotkeyTokenError::from(key_code)));
    }

    #[test]
    fn every_token_reads_as_the_label_of_its_key() {
        let tokens = fixture::token_factory();

        let texts = tokens.map(|token| token.to_string());

        assert_eq!(texts, ["Q", "Esc", "Mouse5", "Mouse4"]);
    }

    #[test]
    fn only_the_token_of_a_letter_has_a_letter() {
        let tokens = fixture::token_factory();

        let letters = tokens.map(|token| token.maybe_letter());

        let letter = Letter::try_from('Q').unwrap();
        assert_eq!(letters, [Some(letter), None, None, None]);
    }

    #[test]
    fn a_letter_or_the_code_of_a_token_makes_the_token() {
        let texts = [" q ", "27", "6", "5"];

        let tokens = texts.map(HotkeyToken::from_str);

        assert_eq!(tokens, fixture::token_factory().map(Ok));
    }

    #[test]
    fn a_text_that_names_no_token_is_an_error() {
        let texts = ["", "1", "65", "F5", "Escape"];

        let tokens = texts.map(HotkeyToken::from_str);

        assert_eq!(tokens, texts.map(|text| Err(HotkeyTokenError::from(text))));
    }
}
