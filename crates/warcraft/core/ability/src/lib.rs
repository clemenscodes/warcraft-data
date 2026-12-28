#![no_std]

extern crate alloc;

mod blueprint;
mod class;

pub use blueprint::AbilityBlueprint;
pub use class::AbilityClass;
use domain_driven_design_application::layer::{DomainLayer, Layer};
use domain_driven_design_application::value_object::ValueObject;
use warcraft_core_grid::Coordinate;
use warcraft_core_identity::ObjectIdentity;
use warcraft_core_quantity::{Chance, Cooldown};

pub const MAXIMUM_ABILITY_LEVEL: usize = 5;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Default)]
pub struct AbilityDefinition {
    blueprint: AbilityBlueprint,
}

impl Layer for AbilityDefinition {
    type Layer = DomainLayer;
}

impl ValueObject for AbilityDefinition {}

impl From<AbilityBlueprint> for AbilityDefinition {
    fn from(blueprint: AbilityBlueprint) -> Self {
        Self { blueprint }
    }
}

impl AbilityDefinition {
    pub fn maximum_level(&self) -> usize {
        self.blueprint.maximum_level
    }

    pub fn class(&self) -> AbilityClass {
        self.blueprint.class
    }

    pub fn cooldowns(&self) -> [Cooldown; MAXIMUM_ABILITY_LEVEL] {
        self.blueprint.cooldowns
    }

    pub fn evasion_chances(&self) -> [Chance; MAXIMUM_ABILITY_LEVEL] {
        self.blueprint.evasion_chances
    }

    pub fn maybe_default_button_position(&self) -> Option<Coordinate> {
        self.blueprint.default_button_position
    }

    pub fn maybe_ubertip(&self) -> Option<&str> {
        self.blueprint.ubertip.as_deref()
    }

    pub fn maybe_code(&self) -> Option<ObjectIdentity> {
        self.blueprint.code
    }

    pub fn maybe_morph_unit(&self) -> Option<ObjectIdentity> {
        self.blueprint.morph_unit
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use alloc::string::String;

    use warcraft_core_grid::{Column, Row};

    #[test]
    fn an_ability_contains_every_value_of_its_blueprint() {
        let default_button_position = Coordinate::from((Column::RightEdge, Row::Bottom));
        let blueprint = AbilityBlueprint {
            maximum_level: 1,
            class: AbilityClass::Ultimate,
            default_button_position: Some(default_button_position),
            ubertip: Some(String::from("Defends.")),
            code: Some(ObjectIdentity::new("Adef")),
            morph_unit: Some(ObjectIdentity::new("Hamg")),
            cooldowns: [10, 8, 6, 0, 0].map(Cooldown::from),
            evasion_chances: [100, 200, 300, 0, 0].map(Chance::from),
        };

        let ability = AbilityDefinition::from(blueprint);

        assert_eq!(ability.maximum_level(), 1);
        assert_eq!(ability.class(), AbilityClass::Ultimate);
        assert_eq!(ability.cooldowns(), [10, 8, 6, 0, 0].map(Cooldown::from));
        assert_eq!(
            ability.evasion_chances(),
            [100, 200, 300, 0, 0].map(Chance::from)
        );
        assert_eq!(
            ability.maybe_default_button_position(),
            Some(default_button_position)
        );
        assert_eq!(ability.maybe_ubertip(), Some("Defends."));
        assert_eq!(ability.maybe_code(), Some(ObjectIdentity::new("Adef")));
        assert_eq!(
            ability.maybe_morph_unit(),
            Some(ObjectIdentity::new("Hamg"))
        );
    }
}
