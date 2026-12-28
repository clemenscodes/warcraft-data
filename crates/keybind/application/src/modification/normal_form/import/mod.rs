use crate::custom_keys::CustomKeys;
use domain_driven_design_application::layer::{ApplicationLayer, Layer};
use domain_driven_design_application::read_model::ReadModel;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct KeysImport {
    custom_keys: CustomKeys,
    ability_count: usize,
    command_count: usize,
}

impl Layer for KeysImport {
    type Layer = ApplicationLayer;
}

impl ReadModel for KeysImport {}

impl From<&keybind_core_modification::normal_form::KeysImport> for KeysImport {
    fn from(keys_import: &keybind_core_modification::normal_form::KeysImport) -> Self {
        Self {
            custom_keys: CustomKeys::from(keys_import.custom_keys().clone()),
            ability_count: keys_import.ability_count(),
            command_count: keys_import.command_count(),
        }
    }
}

impl KeysImport {
    pub fn custom_keys(&self) -> &CustomKeys {
        &self.custom_keys
    }

    pub fn ability_count(&self) -> usize {
        self.ability_count
    }

    pub fn command_count(&self) -> usize {
        self.command_count
    }
}
