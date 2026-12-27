mod blueprint;
mod class;
mod error;
mod off_state;
mod talent_variant;

pub use blueprint::AbilityBlueprint;
pub use class::AbilityClass;
use domain_driven_design_core::layer::{DomainLayer, Layer};
use domain_driven_design_core::value_object::ValueObject;
pub use error::AbilityLevelError;
pub use off_state::{OffState, OffStateBlueprint};
pub use talent_variant::TalentVariant;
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

    pub fn base_cooldown(&self) -> Cooldown {
        self.blueprint.cooldowns[0]
    }

    pub fn has_off_state(&self) -> bool {
        self.blueprint.off_state != OffState::default()
    }

    pub fn has_evasion_chance(&self) -> bool {
        self.blueprint
            .evasion_chances
            .iter()
            .any(|evasion_chance| !evasion_chance.is_zero())
    }

    pub fn try_resolve_cooldown(&self, level: usize) -> Result<Cooldown, AbilityLevelError> {
        self.try_resolve_index(level)
            .map(|index| self.blueprint.cooldowns[index])
    }

    pub fn try_resolve_evasion_chance(&self, level: usize) -> Result<Chance, AbilityLevelError> {
        self.try_resolve_index(level)
            .map(|index| self.blueprint.evasion_chances[index])
    }

    fn try_resolve_index(&self, level: usize) -> Result<usize, AbilityLevelError> {
        let maximum_level = self.blueprint.maximum_level;
        let level_count = maximum_level.min(MAXIMUM_ABILITY_LEVEL);
        let level_error = AbilityLevelError::from((level, maximum_level));
        level
            .checked_sub(1)
            .filter(|index| *index < level_count)
            .ok_or(level_error)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    use warcraft_core_grid::{Column, Row};

    mod fixture {
        use super::{AbilityBlueprint, AbilityDefinition, Chance, Cooldown};

        pub fn ability_factory() -> AbilityDefinition {
            let blueprint = AbilityBlueprint {
                maximum_level: 3,
                cooldowns: [10, 8, 6, 0, 0].map(Cooldown::from),
                evasion_chances: [100, 200, 300, 0, 0].map(Chance::from),
                ..AbilityBlueprint::default()
            };
            AbilityDefinition::from(blueprint)
        }
    }

    #[test]
    fn the_level_zero_and_a_level_beyond_the_maximum_are_errors() {
        let ability = fixture::ability_factory();

        let cooldowns = [0, 4].map(|level| ability.try_resolve_cooldown(level));

        let evasion_chances = [0, 4].map(|level| ability.try_resolve_evasion_chance(level));
        let errors = [0, 4].map(|level| AbilityLevelError::from((level, 3)));
        assert_eq!(cooldowns, errors.map(Err));
        assert_eq!(evasion_chances, errors.map(Err));
    }

    #[test]
    fn every_level_has_its_cooldown() {
        let ability = fixture::ability_factory();

        let cooldowns = [1, 2, 3].map(|level| ability.try_resolve_cooldown(level));

        assert_eq!(cooldowns, [10, 8, 6].map(Cooldown::from).map(Ok));
        assert_eq!(ability.cooldowns(), [10, 8, 6, 0, 0].map(Cooldown::from));
    }

    #[test]
    fn every_level_has_its_evasion_chance() {
        let ability = fixture::ability_factory();

        let evasion_chances = [1, 2, 3].map(|level| ability.try_resolve_evasion_chance(level));

        assert_eq!(evasion_chances, [100, 200, 300].map(Chance::from).map(Ok));
        assert_eq!(
            ability.evasion_chances(),
            [100, 200, 300, 0, 0].map(Chance::from)
        );
    }

    #[test]
    fn a_level_beyond_every_ability_is_an_error_whatever_the_maximum_level() {
        let ability = AbilityDefinition::from(AbilityBlueprint {
            maximum_level: 7,
            ..AbilityBlueprint::default()
        });

        let cooldown = ability.try_resolve_cooldown(6);

        assert_eq!(cooldown, Err(AbilityLevelError::from((6, 7))));
    }

    #[test]
    fn the_base_cooldown_is_the_cooldown_of_the_first_level() {
        let ability = fixture::ability_factory();

        let cooldown = ability.base_cooldown();

        assert_eq!(cooldown, Cooldown::from(10));
    }

    #[test]
    fn only_an_ability_with_a_chance_in_some_level_has_an_evasion_chance() {
        let ability = fixture::ability_factory();
        let default_ability = AbilityDefinition::default();

        let evasion_chances = [ability, default_ability]
            .map(|ability| ability.has_evasion_chance());

        assert_eq!(evasion_chances, [true, false]);
    }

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
            off_state: off_state.clone(),
            ..AbilityBlueprint::default()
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
