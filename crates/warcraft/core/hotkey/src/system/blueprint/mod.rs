use crate::class::SystemHotkeyClass;
use crate::modifier::HotkeyModifier;
use domain_driven_design_core::layer::{DomainLayer, Layer};
use domain_driven_design_core::value_object::ValueObject;
use warcraft_core_identity::ObjectIdentity;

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
