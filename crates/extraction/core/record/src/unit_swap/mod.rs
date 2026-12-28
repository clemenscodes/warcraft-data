use crate::identity::RecordIdentity;
use domain_driven_design_application::layer::{DomainLayer, Layer};
use domain_driven_design_application::value_object::ValueObject;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Default)]
pub struct UnitSwapRecord {
    pub former_unit: RecordIdentity,
    pub replacement_unit: RecordIdentity,
}

impl Layer for UnitSwapRecord {
    type Layer = DomainLayer;
}

impl ValueObject for UnitSwapRecord {}
