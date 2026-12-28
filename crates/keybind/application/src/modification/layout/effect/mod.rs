use crate::custom_keys::CustomKeys;
use domain_driven_design_application::layer::{ApplicationLayer, Layer};
use domain_driven_design_application::read_model::ReadModel;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct LayoutChange {
    custom_keys: CustomKeys,
    change_count: usize,
}

impl Layer for LayoutChange {
    type Layer = ApplicationLayer;
}

impl ReadModel for LayoutChange {}

impl From<&keybind_core_modification::layout::LayoutChange> for LayoutChange {
    fn from(layout_change: &keybind_core_modification::layout::LayoutChange) -> Self {
        Self {
            custom_keys: CustomKeys::from(layout_change.custom_keys().clone()),
            change_count: layout_change.change_count(),
        }
    }
}

impl LayoutChange {
    pub fn custom_keys(&self) -> &CustomKeys {
        &self.custom_keys
    }

    pub fn change_count(&self) -> usize {
        self.change_count
    }
}
