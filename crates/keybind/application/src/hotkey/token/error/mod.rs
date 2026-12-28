use domain_driven_design_application::layer::{ApplicationLayer, Layer};
use std::fmt;
#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct HotkeyTokenError {
    content: keybind_core_hotkey::HotkeyTokenError,
}

impl Layer for HotkeyTokenError {
    type Layer = ApplicationLayer;
}

impl From<keybind_core_hotkey::HotkeyTokenError> for HotkeyTokenError {
    fn from(content: keybind_core_hotkey::HotkeyTokenError) -> Self {
        Self { content }
    }
}

impl fmt::Display for HotkeyTokenError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(formatter, "{}", self.content)
    }
}

impl std::error::Error for HotkeyTokenError {}
