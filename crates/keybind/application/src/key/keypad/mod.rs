use domain_driven_design_application::layer::{ApplicationLayer, Layer};
#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Copy)]
pub struct KeypadKey {
    content: keybind_core_key::keypad::KeypadKey,
}

impl Layer for KeypadKey {
    type Layer = ApplicationLayer;
}

impl From<keybind_core_key::keypad::KeypadKey> for KeypadKey {
    fn from(content: keybind_core_key::keypad::KeypadKey) -> Self {
        Self { content }
    }
}

impl From<KeypadKey> for keybind_core_key::keypad::KeypadKey {
    fn from(keypad_key: KeypadKey) -> Self {
        keypad_key.content
    }
}
