use crate::class::SystemHotkeyClass;
use crate::modifier::HotkeyModifier;
use alloc::string::String;
use domain_driven_design_application::layer::{DomainLayer, Layer};
use domain_driven_design_application::value_object::ValueObject;
use keybind_core_identity::ObjectIdentity;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct SystemHotkeyBlueprint {
    pub section: ObjectIdentity,
    pub comment: String,
    pub default_key_code: u32,
    pub default_modifier: HotkeyModifier,
    pub class: SystemHotkeyClass,
}

impl Layer for SystemHotkeyBlueprint {
    type Layer = DomainLayer;
}

impl ValueObject for SystemHotkeyBlueprint {}
