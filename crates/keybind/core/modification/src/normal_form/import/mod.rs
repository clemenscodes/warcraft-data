use domain_driven_design_application::layer::{DomainLayer, Layer};
use domain_driven_design_application::value_object::ValueObject;
use keybind_core_custom_keys::CustomKeys;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Default)]
pub struct KeysImport {
    custom_keys: CustomKeys,
    ability_count: usize,
    command_count: usize,
}

impl Layer for KeysImport {
    type Layer = DomainLayer;
}

impl ValueObject for KeysImport {}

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

impl From<(CustomKeys, usize, usize)> for KeysImport {
    fn from((custom_keys, ability_count, command_count): (CustomKeys, usize, usize)) -> Self {
        Self {
            custom_keys,
            ability_count,
            command_count,
        }
    }
}
