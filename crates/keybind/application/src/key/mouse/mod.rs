use domain_driven_design_application::layer::{ApplicationLayer, Layer};
#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Copy)]
pub enum MouseButton {
    BackButton,
    ForwardButton,
}

impl Layer for MouseButton {
    type Layer = ApplicationLayer;
}

impl From<keybind_core_key::mouse::MouseButton> for MouseButton {
    fn from(mouse_button: keybind_core_key::mouse::MouseButton) -> Self {
        match mouse_button {
            keybind_core_key::mouse::MouseButton::BackButton => Self::BackButton,
            keybind_core_key::mouse::MouseButton::ForwardButton => Self::ForwardButton,
        }
    }
}

impl From<MouseButton> for keybind_core_key::mouse::MouseButton {
    fn from(mouse_button: MouseButton) -> Self {
        match mouse_button {
            MouseButton::BackButton => Self::BackButton,
            MouseButton::ForwardButton => Self::ForwardButton,
        }
    }
}
