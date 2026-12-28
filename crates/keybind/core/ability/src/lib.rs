#![no_std]

extern crate alloc;

mod blueprint;
mod class;
mod off_state;
mod talent_variant;

pub use blueprint::AbilityBlueprint;
pub use class::AbilityClass;
use domain_driven_design_application::layer::{DomainLayer, Layer};
use domain_driven_design_application::value_object::ValueObject;
use keybind_core_grid::Coordinate;
use keybind_core_identity::ObjectIdentity;
pub use off_state::{OffState, OffStateBlueprint};
pub use talent_variant::TalentVariant;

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

    pub fn maybe_default_button_position(&self) -> Option<Coordinate> {
        self.blueprint.default_button_position
    }

    pub fn maybe_default_research_button_position(&self) -> Option<Coordinate> {
        self.blueprint.default_research_button_position
    }

    pub fn maybe_ubertip(&self) -> Option<&str> {
        self.blueprint.ubertip.as_deref()
    }

    pub fn maybe_research_ubertip(&self) -> Option<&str> {
        self.blueprint.research_ubertip.as_deref()
    }

    pub fn maybe_code(&self) -> Option<ObjectIdentity> {
        self.blueprint.code
    }

    pub fn maybe_morph_unit(&self) -> Option<ObjectIdentity> {
        self.blueprint.morph_unit
    }

    pub fn off_state(&self) -> &OffState {
        &self.blueprint.off_state
    }

    pub fn counterparts(&self) -> &[ObjectIdentity] {
        &self.blueprint.counterparts
    }

    pub fn has_off_state(&self) -> bool {
        self.blueprint.off_state != OffState::default()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use alloc::string::String;
    use alloc::vec;

    use keybind_core_grid::{Column, Row};

    #[test]
    fn an_ability_contains_every_value_of_its_blueprint() {
        let default_button_position = Coordinate::from((Column::RightEdge, Row::Bottom));
        let default_research_button_position = Coordinate::from((Column::LeftEdge, Row::Top));
        let off_state = OffState::from(OffStateBlueprint {
            tip: Some(String::from("Stop Defending")),
            ..OffStateBlueprint::default()
        });
        let blueprint = AbilityBlueprint {
            maximum_level: 1,
            class: AbilityClass::Ultimate,
            default_button_position: Some(default_button_position),
            default_research_button_position: Some(default_research_button_position),
            ubertip: Some(String::from("Defends.")),
            research_ubertip: Some(String::from("Learns to defend.")),
            code: Some(ObjectIdentity::new("Adef")),
            morph_unit: Some(ObjectIdentity::new("Hamg")),
            counterparts: vec![ObjectIdentity::new("Abu3")],
            off_state: off_state.clone(),
        };

        let ability = AbilityDefinition::from(blueprint);

        assert_eq!(ability.maximum_level(), 1);
        assert_eq!(ability.class(), AbilityClass::Ultimate);
        assert_eq!(
            ability.maybe_default_button_position(),
            Some(default_button_position)
        );
        assert_eq!(
            ability.maybe_default_research_button_position(),
            Some(default_research_button_position)
        );
        assert_eq!(ability.maybe_ubertip(), Some("Defends."));
        assert_eq!(ability.maybe_research_ubertip(), Some("Learns to defend."));
        assert_eq!(ability.maybe_code(), Some(ObjectIdentity::new("Adef")));
        assert_eq!(
            ability.maybe_morph_unit(),
            Some(ObjectIdentity::new("Hamg"))
        );
        assert_eq!(ability.counterparts(), [ObjectIdentity::new("Abu3")]);
        assert_eq!(ability.off_state(), &off_state);
        assert!(ability.has_off_state());
    }

    #[test]
    fn an_ability_without_any_value_of_an_off_state_has_none() {
        let ability = AbilityDefinition::default();

        let off_state = ability.has_off_state();

        assert!(!off_state);
    }
}
