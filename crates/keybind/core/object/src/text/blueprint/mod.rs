use alloc::string::String;
use alloc::vec::Vec;
use domain_driven_design_application::layer::{DomainLayer, Layer};
use domain_driven_design_application::value_object::ValueObject;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Default)]
pub struct ObjectTextBlueprint {
    pub tip_levels: Vec<String>,
    pub ubertip_levels: Vec<String>,
    pub off_tip: Option<String>,
    pub off_ubertip: Option<String>,
}

impl Layer for ObjectTextBlueprint {
    type Layer = DomainLayer;
}

impl ValueObject for ObjectTextBlueprint {}
