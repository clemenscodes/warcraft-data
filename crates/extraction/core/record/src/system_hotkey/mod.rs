use crate::identity::RecordIdentity;
use domain_driven_design_core::layer::{DomainLayer, Layer};
use domain_driven_design_core::value_object::ValueObject;
use warcraft_core_hotkey::{HotkeyModifier, SystemHotkeyClass};

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct SystemHotkeyRecord {
    pub section: RecordIdentity,
    pub comment: String,
    pub default_key_code: u32,
    pub default_modifier: HotkeyModifier,
    pub class: SystemHotkeyClass,
}

impl Layer for SystemHotkeyRecord {
    type Layer = DomainLayer;
}

impl ValueObject for SystemHotkeyRecord {}
