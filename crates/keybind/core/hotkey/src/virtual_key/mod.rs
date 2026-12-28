use crate::token::HotkeyToken;
use core::fmt;
use domain_driven_design_application::layer::{DomainLayer, Layer};
use domain_driven_design_application::value_object::ValueObject;
use keybind_core_key::KeyCode;
use keybind_core_key::mouse::MouseButton;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Copy, Default)]
pub struct VirtualKey {
    code: u32,
}

impl Layer for VirtualKey {
    type Layer = DomainLayer;
}

impl ValueObject for VirtualKey {}

impl VirtualKey {
    pub fn code(&self) -> u32 {
        self.code
    }

    pub fn maybe_token(&self) -> Option<HotkeyToken> {
        match self.code {
            5 => Some(HotkeyToken::from(MouseButton::BackButton)),
            6 => Some(HotkeyToken::from(MouseButton::ForwardButton)),
            27 => Some(HotkeyToken::EscapeKey),
            _ => None,
        }
    }
}

impl From<u32> for VirtualKey {
    fn from(code: u32) -> Self {
        Self { code }
    }
}

impl From<KeyCode> for VirtualKey {
    fn from(key_code: KeyCode) -> Self {
        let code = u32::from(key_code);
        Self { code }
    }
}

impl fmt::Display for VirtualKey {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(formatter, "{}", self.code)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use alloc::string::ToString;

    #[test]
    fn a_virtual_key_contains_and_reads_as_its_code() {
        let key_code = KeyCode::TabKey;

        let virtual_key = VirtualKey::from(key_code);

        assert_eq!(virtual_key.code(), 9);
        assert_eq!(virtual_key.to_string(), "9");
    }

    #[test]
    fn only_escape_and_the_buttons_of_the_mouse_have_a_token() {
        let virtual_keys = [5, 6, 27, 65].map(VirtualKey::from);

        let tokens = virtual_keys.map(|virtual_key| virtual_key.maybe_token());

        let expectation = [
            Some(HotkeyToken::from(MouseButton::BackButton)),
            Some(HotkeyToken::from(MouseButton::ForwardButton)),
            Some(HotkeyToken::EscapeKey),
            None,
        ];
        assert_eq!(tokens, expectation);
    }
}
