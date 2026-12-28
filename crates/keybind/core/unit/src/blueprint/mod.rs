use crate::kind::UnitKind;
use alloc::vec::Vec;
use domain_driven_design_application::layer::{DomainLayer, Layer};
use domain_driven_design_application::value_object::ValueObject;
use keybind_core_identity::ObjectIdentity;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Default)]
pub struct UnitBlueprint {
    pub kind: UnitKind,
    pub abilities: Vec<ObjectIdentity>,
    pub hero_abilities: Vec<ObjectIdentity>,
    pub researches: Vec<ObjectIdentity>,
    pub structures: Vec<ObjectIdentity>,
    pub trained_units: Vec<ObjectIdentity>,
    pub sold_items: Vec<ObjectIdentity>,
    pub sold_units: Vec<ObjectIdentity>,
    pub commands: Vec<ObjectIdentity>,
}

impl Layer for UnitBlueprint {
    type Layer = DomainLayer;
}

impl ValueObject for UnitBlueprint {}
