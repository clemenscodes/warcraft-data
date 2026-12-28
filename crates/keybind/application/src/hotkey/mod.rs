mod ability;
mod button_role;
mod target;
pub mod token;

pub use ability::AbilityIdentity;
pub use button_role::ButtonRole;
use domain_driven_design_application::layer::{ApplicationLayer, Layer};
use std::fmt;
pub use target::HotkeyTarget;
pub use token::HotkeyToken;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Copy)]
pub struct Hotkey {
    content: keybind_core_hotkey::Hotkey,
}

impl Layer for Hotkey {
    type Layer = ApplicationLayer;
}

impl From<keybind_core_hotkey::Hotkey> for Hotkey {
    fn from(content: keybind_core_hotkey::Hotkey) -> Self {
        Self { content }
    }
}

impl Hotkey {
    pub fn maybe_first_token(&self) -> Option<HotkeyToken> {
        self.content.maybe_first_token().map(HotkeyToken::from)
    }
}

impl fmt::Display for Hotkey {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(formatter, "{}", self.content)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_hotkey_with_several_levels_has_the_token_of_the_first() {
        let content: keybind_core_hotkey::Hotkey = "Q,W".parse().unwrap();

        let hotkey = Hotkey::from(content);

        assert_eq!(hotkey.maybe_first_token(), "Q".parse().ok());
        assert_eq!(hotkey.to_string(), "Q,W");
    }
}
