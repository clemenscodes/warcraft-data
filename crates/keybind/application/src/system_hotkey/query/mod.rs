use crate::custom_keys::CustomKeys;
use crate::system_hotkey::SystemHotkeyOverview;
use domain_driven_design_application::layer::{ApplicationLayer, Layer};
use domain_driven_design_application::query::Query;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Copy)]
pub struct SystemHotkeyQuery<'keys> {
    custom_keys: &'keys CustomKeys,
}

impl Layer for SystemHotkeyQuery<'_> {
    type Layer = ApplicationLayer;
}

impl Query for SystemHotkeyQuery<'_> {
    type Output = SystemHotkeyOverview;
}

impl<'keys> From<&'keys CustomKeys> for SystemHotkeyQuery<'keys> {
    fn from(custom_keys: &'keys CustomKeys) -> Self {
        Self { custom_keys }
    }
}

impl<'keys> SystemHotkeyQuery<'keys> {
    pub(super) fn custom_keys(&self) -> &'keys CustomKeys {
        self.custom_keys
    }
}
