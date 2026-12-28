mod error;

use crate::key::KeyCode;
use crate::key::letter::Letter;
use crate::key::mouse::MouseButton;
use domain_driven_design_application::layer::{ApplicationLayer, Layer};
pub use error::HotkeyTokenError;
use std::fmt;
use std::str::FromStr;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Copy)]
pub enum HotkeyToken {
    Letter { letter: Letter },
    EscapeKey,
    MouseButton { mouse_button: MouseButton },
}

impl Layer for HotkeyToken {
    type Layer = ApplicationLayer;
}

impl From<keybind_core_hotkey::HotkeyToken> for HotkeyToken {
    fn from(hotkey_token: keybind_core_hotkey::HotkeyToken) -> Self {
        match hotkey_token {
            keybind_core_hotkey::HotkeyToken::Letter { letter } => Self::Letter {
                letter: Letter::from(letter),
            },
            keybind_core_hotkey::HotkeyToken::EscapeKey => Self::EscapeKey,
            keybind_core_hotkey::HotkeyToken::MouseButton { mouse_button } => Self::MouseButton {
                mouse_button: MouseButton::from(mouse_button),
            },
        }
    }
}

impl From<HotkeyToken> for keybind_core_hotkey::HotkeyToken {
    fn from(hotkey_token: HotkeyToken) -> Self {
        match hotkey_token {
            HotkeyToken::Letter { letter } => Self::Letter {
                letter: keybind_core_key::letter::Letter::from(letter),
            },
            HotkeyToken::EscapeKey => Self::EscapeKey,
            HotkeyToken::MouseButton { mouse_button } => Self::MouseButton {
                mouse_button: keybind_core_key::mouse::MouseButton::from(mouse_button),
            },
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
    fn from(hotkey_token: HotkeyToken) -> Self {
        let core_token = keybind_core_hotkey::HotkeyToken::from(hotkey_token);
        Self::from(keybind_core_key::KeyCode::from(core_token))
    }
}

impl TryFrom<KeyCode> for HotkeyToken {
    type Error = HotkeyTokenError;

    fn try_from(key_code: KeyCode) -> Result<Self, Self::Error> {
        let core_code = keybind_core_key::KeyCode::from(key_code);
        let core_token = keybind_core_hotkey::HotkeyToken::try_from(core_code);
        core_token.map(Self::from).map_err(HotkeyTokenError::from)
    }
}

impl FromStr for HotkeyToken {
    type Err = HotkeyTokenError;

    fn from_str(text: &str) -> Result<Self, Self::Err> {
        let core_token = text.parse::<keybind_core_hotkey::HotkeyToken>();
        core_token.map(Self::from).map_err(HotkeyTokenError::from)
    }
}

impl HotkeyToken {
    pub fn maybe_letter(&self) -> Option<Letter> {
        match self {
            Self::Letter { letter } => Some(*letter),
            Self::EscapeKey | Self::MouseButton { .. } => None,
        }
    }
}

impl fmt::Display for HotkeyToken {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        let core_token = keybind_core_hotkey::HotkeyToken::from(*self);
        write!(formatter, "{core_token}")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_token_survives_its_key() {
        let letter = Letter::try_from('Q').unwrap();
        let hotkey_tokens = [
            HotkeyToken::from(letter),
            HotkeyToken::EscapeKey,
            HotkeyToken::from(MouseButton::BackButton),
            HotkeyToken::from(MouseButton::ForwardButton),
        ];

        let key_codes = hotkey_tokens.map(KeyCode::from);

        let texts = hotkey_tokens.map(|hotkey_token| hotkey_token.to_string());
        let letters = hotkey_tokens.map(|hotkey_token| hotkey_token.maybe_letter());
        assert_eq!(key_codes.map(HotkeyToken::try_from), hotkey_tokens.map(Ok));
        assert_eq!(texts, ["Q", "Esc", "Mouse4", "Mouse5"]);
        assert_eq!(letters, [Some(letter), None, None, None]);
    }

    #[test]
    fn a_key_and_a_text_without_a_token_are_errors() {
        let key_code = KeyCode::TabKey;

        let error = HotkeyToken::try_from(key_code).unwrap_err();

        let text_error = "QW".parse::<HotkeyToken>().unwrap_err();
        assert_eq!(error.to_string(), "the key Tab is no token of a hotkey");
        assert_eq!(text_error.to_string(), "`QW` names no token of a hotkey");
    }
}
