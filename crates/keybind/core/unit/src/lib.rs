#![no_std]

extern crate alloc;

mod blueprint;
mod kind;

pub use blueprint::UnitBlueprint;
use domain_driven_design_application::layer::{DomainLayer, Layer};
use domain_driven_design_application::value_object::ValueObject;
use keybind_core_identity::ObjectIdentity;
pub use kind::UnitKind;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Default)]
pub struct UnitDefinition {
    blueprint: UnitBlueprint,
}

impl Layer for UnitDefinition {
    type Layer = DomainLayer;
}

impl ValueObject for UnitDefinition {}

impl From<UnitBlueprint> for UnitDefinition {
    fn from(blueprint: UnitBlueprint) -> Self {
        Self { blueprint }
    }
}

impl UnitDefinition {
    pub fn kind(&self) -> UnitKind {
        self.blueprint.kind
    }

    pub fn abilities(&self) -> &[ObjectIdentity] {
        &self.blueprint.abilities
    }

    pub fn hero_abilities(&self) -> &[ObjectIdentity] {
        &self.blueprint.hero_abilities
    }

    pub fn researches(&self) -> &[ObjectIdentity] {
        &self.blueprint.researches
    }

    pub fn structures(&self) -> &[ObjectIdentity] {
        &self.blueprint.structures
    }

    pub fn trained_units(&self) -> &[ObjectIdentity] {
        &self.blueprint.trained_units
    }

    pub fn sold_items(&self) -> &[ObjectIdentity] {
        &self.blueprint.sold_items
    }

    pub fn sold_units(&self) -> &[ObjectIdentity] {
        &self.blueprint.sold_units
    }

    pub fn commands(&self) -> &[ObjectIdentity] {
        &self.blueprint.commands
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use alloc::vec;

    #[test]
    fn a_unit_contains_every_value_of_its_blueprint() {
        let blueprint = UnitBlueprint {
            kind: UnitKind::Hero,
            abilities: vec![ObjectIdentity::new("AInv")],
            hero_abilities: vec![ObjectIdentity::new("AHhb")],
            researches: vec![ObjectIdentity::new("Rhde")],
            structures: vec![ObjectIdentity::new("htow")],
            trained_units: vec![ObjectIdentity::new("hfoo")],
            sold_items: vec![ObjectIdentity::new("phea")],
            sold_units: vec![ObjectIdentity::new("nanm")],
            commands: vec![ObjectIdentity::new("CmdStop")],
        };

        let unit = UnitDefinition::from(blueprint);

        assert_eq!(unit.kind(), UnitKind::Hero);
        assert_eq!(unit.abilities(), [ObjectIdentity::new("AInv")]);
        assert_eq!(unit.hero_abilities(), [ObjectIdentity::new("AHhb")]);
        assert_eq!(unit.researches(), [ObjectIdentity::new("Rhde")]);
        assert_eq!(unit.structures(), [ObjectIdentity::new("htow")]);
        assert_eq!(unit.trained_units(), [ObjectIdentity::new("hfoo")]);
        assert_eq!(unit.sold_items(), [ObjectIdentity::new("phea")]);
        assert_eq!(unit.sold_units(), [ObjectIdentity::new("nanm")]);
        assert_eq!(unit.commands(), [ObjectIdentity::new("CmdStop")]);
    }
}
