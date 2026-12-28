pub mod modifier;

mod class;

use crate::identity::RecordIdentity;
use alloc::string::String;
pub use class::SystemHotkeyClass;
use domain_driven_design_application::layer::{DomainLayer, Layer};
use domain_driven_design_application::value_object::ValueObject;
use modifier::HotkeyModifier;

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
