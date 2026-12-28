pub mod digit;
pub mod error;
pub mod function;
pub mod keypad;
pub mod letter;
pub mod mouse;
pub mod punctuation;

use digit::Digit;
use domain_driven_design_application::layer::{ApplicationLayer, Layer};
use error::KeyCodeError;
use function::FunctionKey;
use keypad::KeypadKey;
use letter::Letter;
use mouse::MouseButton;
use punctuation::Punctuation;
use std::fmt;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Copy)]
pub enum KeyCode {
    Letter { letter: Letter },
    Digit { digit: Digit },
    FunctionKey { function_key: FunctionKey },
    KeypadKey { keypad_key: KeypadKey },
    Punctuation { punctuation: Punctuation },
    MouseButton { mouse_button: MouseButton },
    BackspaceKey,
    TabKey,
    EnterKey,
    ShiftKey,
    ControlKey,
    AlternateKey,
    PauseKey,
    CapitalLockKey,
    EscapeKey,
    SpaceKey,
    PageUpKey,
    PageDownKey,
    EndKey,
    HomeKey,
    LeftKey,
    UpKey,
    RightKey,
    DownKey,
    InsertKey,
    DeleteKey,
    NumericLockKey,
    ScrollLockKey,
}

impl Layer for KeyCode {
    type Layer = ApplicationLayer;
}

impl From<keybind_core_key::KeyCode> for KeyCode {
    fn from(key_code: keybind_core_key::KeyCode) -> Self {
        match key_code {
            keybind_core_key::KeyCode::Letter { letter } => Self::Letter {
                letter: Letter::from(letter),
            },
            keybind_core_key::KeyCode::Digit { digit } => Self::Digit {
                digit: Digit::from(digit),
            },
            keybind_core_key::KeyCode::FunctionKey { function_key } => Self::FunctionKey {
                function_key: FunctionKey::from(function_key),
            },
            keybind_core_key::KeyCode::KeypadKey { keypad_key } => Self::KeypadKey {
                keypad_key: KeypadKey::from(keypad_key),
            },
            keybind_core_key::KeyCode::Punctuation { punctuation } => Self::Punctuation {
                punctuation: Punctuation::from(punctuation),
            },
            keybind_core_key::KeyCode::MouseButton { mouse_button } => Self::MouseButton {
                mouse_button: MouseButton::from(mouse_button),
            },
            keybind_core_key::KeyCode::BackspaceKey => Self::BackspaceKey,
            keybind_core_key::KeyCode::TabKey => Self::TabKey,
            keybind_core_key::KeyCode::EnterKey => Self::EnterKey,
            keybind_core_key::KeyCode::ShiftKey => Self::ShiftKey,
            keybind_core_key::KeyCode::ControlKey => Self::ControlKey,
            keybind_core_key::KeyCode::AlternateKey => Self::AlternateKey,
            keybind_core_key::KeyCode::PauseKey => Self::PauseKey,
            keybind_core_key::KeyCode::CapitalLockKey => Self::CapitalLockKey,
            keybind_core_key::KeyCode::EscapeKey => Self::EscapeKey,
            keybind_core_key::KeyCode::SpaceKey => Self::SpaceKey,
            keybind_core_key::KeyCode::PageUpKey => Self::PageUpKey,
            keybind_core_key::KeyCode::PageDownKey => Self::PageDownKey,
            keybind_core_key::KeyCode::EndKey => Self::EndKey,
            keybind_core_key::KeyCode::HomeKey => Self::HomeKey,
            keybind_core_key::KeyCode::LeftKey => Self::LeftKey,
            keybind_core_key::KeyCode::UpKey => Self::UpKey,
            keybind_core_key::KeyCode::RightKey => Self::RightKey,
            keybind_core_key::KeyCode::DownKey => Self::DownKey,
            keybind_core_key::KeyCode::InsertKey => Self::InsertKey,
            keybind_core_key::KeyCode::DeleteKey => Self::DeleteKey,
            keybind_core_key::KeyCode::NumericLockKey => Self::NumericLockKey,
            keybind_core_key::KeyCode::ScrollLockKey => Self::ScrollLockKey,
        }
    }
}

impl From<KeyCode> for keybind_core_key::KeyCode {
    fn from(key_code: KeyCode) -> Self {
        match key_code {
            KeyCode::Letter { letter } => Self::Letter {
                letter: keybind_core_key::letter::Letter::from(letter),
            },
            KeyCode::Digit { digit } => Self::Digit {
                digit: keybind_core_key::digit::Digit::from(digit),
            },
            KeyCode::FunctionKey { function_key } => Self::FunctionKey {
                function_key: keybind_core_key::function::FunctionKey::from(function_key),
            },
            KeyCode::KeypadKey { keypad_key } => Self::KeypadKey {
                keypad_key: keybind_core_key::keypad::KeypadKey::from(keypad_key),
            },
            KeyCode::Punctuation { punctuation } => Self::Punctuation {
                punctuation: keybind_core_key::punctuation::Punctuation::from(punctuation),
            },
            KeyCode::MouseButton { mouse_button } => Self::MouseButton {
                mouse_button: keybind_core_key::mouse::MouseButton::from(mouse_button),
            },
            KeyCode::BackspaceKey => Self::BackspaceKey,
            KeyCode::TabKey => Self::TabKey,
            KeyCode::EnterKey => Self::EnterKey,
            KeyCode::ShiftKey => Self::ShiftKey,
            KeyCode::ControlKey => Self::ControlKey,
            KeyCode::AlternateKey => Self::AlternateKey,
            KeyCode::PauseKey => Self::PauseKey,
            KeyCode::CapitalLockKey => Self::CapitalLockKey,
            KeyCode::EscapeKey => Self::EscapeKey,
            KeyCode::SpaceKey => Self::SpaceKey,
            KeyCode::PageUpKey => Self::PageUpKey,
            KeyCode::PageDownKey => Self::PageDownKey,
            KeyCode::EndKey => Self::EndKey,
            KeyCode::HomeKey => Self::HomeKey,
            KeyCode::LeftKey => Self::LeftKey,
            KeyCode::UpKey => Self::UpKey,
            KeyCode::RightKey => Self::RightKey,
            KeyCode::DownKey => Self::DownKey,
            KeyCode::InsertKey => Self::InsertKey,
            KeyCode::DeleteKey => Self::DeleteKey,
            KeyCode::NumericLockKey => Self::NumericLockKey,
            KeyCode::ScrollLockKey => Self::ScrollLockKey,
        }
    }
}

impl TryFrom<u32> for KeyCode {
    type Error = KeyCodeError;

    fn try_from(code: u32) -> Result<Self, Self::Error> {
        let key_code = keybind_core_key::KeyCode::try_from(code);
        key_code.map(Self::from).map_err(KeyCodeError::from)
    }
}

impl From<KeyCode> for u32 {
    fn from(key_code: KeyCode) -> Self {
        let core_code = keybind_core_key::KeyCode::from(key_code);
        Self::from(core_code)
    }
}

impl fmt::Display for KeyCode {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        let core_code = keybind_core_key::KeyCode::from(*self);
        write!(formatter, "{core_code}")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_key_the_game_accepts_survives_its_code() {
        let codes = (0..=u32::from(u8::MAX))
            .filter(|code| keybind_core_key::KeyCode::try_from(*code).is_ok());
        let codes: Vec<u32> = codes.collect();

        let key_codes = codes.iter().copied().map(KeyCode::try_from);

        let key_codes = key_codes.map(|key_code| key_code.map(u32::from));
        assert!(codes.len() > 80);
        assert_eq!(key_codes.collect::<Result<Vec<_>, _>>(), Ok(codes));
    }

    #[test]
    fn a_key_has_the_name_of_its_cap() {
        let key_codes = [KeyCode::EscapeKey, KeyCode::SpaceKey, KeyCode::TabKey];

        let texts = key_codes.map(|key_code| key_code.to_string());

        assert_eq!(texts, ["Esc", "Space", "Tab"]);
    }

    #[test]
    fn a_code_without_a_key_is_an_error() {
        let code = u32::MAX;

        let error = KeyCode::try_from(code).unwrap_err();

        assert_eq!(
            error.to_string(),
            "the code 4294967295 is no key Warcraft III accepts"
        );
    }
}
