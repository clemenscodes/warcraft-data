use alloc::string::String;
use domain_driven_design_application::layer::{DomainLayer, Layer};
use domain_driven_design_application::value_object::ValueObject;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Default)]
pub struct SectionHotkeysBlueprint {
    pub section: String,
    pub hotkey: Option<String>,
    pub off_hotkey: Option<String>,
    pub research_hotkey: Option<String>,
}

impl Layer for SectionHotkeysBlueprint {
    type Layer = DomainLayer;
}

impl ValueObject for SectionHotkeysBlueprint {}
