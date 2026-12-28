use domain_driven_design_application::layer::{DomainLayer, Layer};
use domain_driven_design_application::value_object::ValueObject;
use keybind_core_binding::Binding;
use keybind_core_custom_keys::CustomKeys;
use keybind_core_identity::ObjectIdentity;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Default)]
pub struct LayoutChange {
    custom_keys: CustomKeys,
    change_count: usize,
}

impl Layer for LayoutChange {
    type Layer = DomainLayer;
}

impl ValueObject for LayoutChange {}

impl LayoutChange {
    pub fn custom_keys(&self) -> &CustomKeys {
        &self.custom_keys
    }

    pub fn change_count(&self) -> usize {
        self.change_count
    }

    pub(crate) fn insert_binding(
        self,
        object_identity: ObjectIdentity,
        binding: impl Into<Binding>,
        change_count: usize,
    ) -> Self {
        Self {
            custom_keys: self.custom_keys.insert_binding(object_identity, binding),
            change_count: self.change_count + change_count,
        }
    }
}

impl From<(CustomKeys, usize)> for LayoutChange {
    fn from((custom_keys, change_count): (CustomKeys, usize)) -> Self {
        Self {
            custom_keys,
            change_count,
        }
    }
}
