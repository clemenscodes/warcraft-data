use domain_driven_design_application::layer::{DomainLayer, Layer};
use domain_driven_design_application::value_object::ValueObject;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Copy, Default)]
pub struct UpgradeRecord {
    pub maximum_level: usize,
}

impl Layer for UpgradeRecord {
    type Layer = DomainLayer;
}

impl ValueObject for UpgradeRecord {}
