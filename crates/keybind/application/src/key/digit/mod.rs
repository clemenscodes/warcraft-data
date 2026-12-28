use domain_driven_design_application::layer::{ApplicationLayer, Layer};
#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Copy)]
pub struct Digit {
    content: keybind_core_key::digit::Digit,
}

impl Layer for Digit {
    type Layer = ApplicationLayer;
}

impl From<keybind_core_key::digit::Digit> for Digit {
    fn from(content: keybind_core_key::digit::Digit) -> Self {
        Self { content }
    }
}

impl From<Digit> for keybind_core_key::digit::Digit {
    fn from(digit: Digit) -> Self {
        digit.content
    }
}
