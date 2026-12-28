use crate::coordinate::Coordinate;
use crate::hotkey::Hotkey;
use domain_driven_design_application::layer::{ApplicationLayer, Layer};
use domain_driven_design_application::read_model::ReadModel;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Copy)]
pub struct ButtonBinding<'keys> {
    content: &'keys keybind_core_binding::ability::ButtonBinding,
}

impl Layer for ButtonBinding<'_> {
    type Layer = ApplicationLayer;
}

impl ReadModel for ButtonBinding<'_> {}

impl<'keys> From<&'keys keybind_core_binding::ability::ButtonBinding> for ButtonBinding<'keys> {
    fn from(content: &'keys keybind_core_binding::ability::ButtonBinding) -> Self {
        Self { content }
    }
}

impl<'keys> ButtonBinding<'keys> {
    pub fn maybe_hotkey(&self) -> Option<Hotkey> {
        self.content.maybe_hotkey().map(Hotkey::from)
    }

    pub fn maybe_position(&self) -> Option<Coordinate> {
        self.content.maybe_position().map(Coordinate::from)
    }

    pub fn maybe_tip(&self) -> Option<&'keys str> {
        self.content.maybe_tip()
    }
}
