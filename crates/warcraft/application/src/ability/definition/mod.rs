use crate::ability::{AbilityClass, MAXIMUM_ABILITY_LEVEL};
use crate::grid::Coordinate;
use crate::identity::ObjectIdentity;
use crate::quantity::{Chance, Cooldown};
use domain_driven_design_application::layer::{ApplicationLayer, Layer};
use domain_driven_design_application::read_model::ReadModel;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Copy)]
pub struct AbilityDefinition<'catalog> {
    ability: &'catalog warcraft_core_ability::AbilityDefinition,
}

impl Layer for AbilityDefinition<'_> {
    type Layer = ApplicationLayer;
}

impl ReadModel for AbilityDefinition<'_> {}

impl<'catalog> From<&'catalog warcraft_core_ability::AbilityDefinition>
    for AbilityDefinition<'catalog>
{
    fn from(ability: &'catalog warcraft_core_ability::AbilityDefinition) -> Self {
        Self { ability }
    }
}

impl<'catalog> AbilityDefinition<'catalog> {
    pub fn maximum_level(&self) -> usize {
        self.ability.maximum_level()
    }

    pub fn class(&self) -> AbilityClass {
        AbilityClass::from(self.ability.class())
    }

    pub fn cooldowns(&self) -> [Cooldown; MAXIMUM_ABILITY_LEVEL] {
        self.ability.cooldowns().map(Cooldown::from)
    }

    pub fn evasion_chances(&self) -> [Chance; MAXIMUM_ABILITY_LEVEL] {
        self.ability.evasion_chances().map(Chance::from)
    }

    pub fn maybe_default_button_position(&self) -> Option<Coordinate> {
        let position = self.ability.maybe_default_button_position();
        position.map(Coordinate::from)
    }

    pub fn maybe_ubertip(&self) -> Option<&'catalog str> {
        self.ability.maybe_ubertip()
    }

    pub fn maybe_code(&self) -> Option<ObjectIdentity> {
        self.ability.maybe_code().map(ObjectIdentity::from)
    }

    pub fn maybe_morph_unit(&self) -> Option<ObjectIdentity> {
        self.ability.maybe_morph_unit().map(ObjectIdentity::from)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::catalog::record::object::definition::ability::AbilityRecord;
    use crate::catalog::record::object::definition::ability::off_state::OffStateRecord;
    use crate::grid::{Column, Row};

    #[test]
    fn an_ability_reads_as_its_record_states() {
        let record = AbilityRecord {
            maximum_level: 3,
            class: AbilityClass::Ultimate,
            cooldowns: [9000, 8000, 7000, 0, 0],
            evasion_chances: [100, 200, 300, 0, 0],
            default_button_position: Some(Coordinate::from((Column::LeftEdge, Row::Bottom))),
            default_research_button_position: Some(Coordinate::from((
                Column::LeftCenter,
                Row::Top,
            ))),
            ubertip: Some(String::from("Burns.")),
            research_ubertip: Some(String::from("Burns more.")),
            code: Some("AHfs"),
            morph_unit: Some("hfoo"),
            off_state: OffStateRecord {
                tip: Some(String::from("Stop")),
                ..OffStateRecord::default()
            },
        };
        let core_definition = warcraft_core_ability::AbilityDefinition::from(record);

        let definition = AbilityDefinition::from(&core_definition);

        assert_eq!(definition.maximum_level(), 3);
        assert_eq!(definition.class(), AbilityClass::Ultimate);
        assert_eq!(
            definition.cooldowns(),
            [9000, 8000, 7000, 0, 0].map(Cooldown::from)
        );
        assert_eq!(
            definition.evasion_chances(),
            [100, 200, 300, 0, 0].map(Chance::from)
        );
        assert_eq!(
            definition.maybe_default_button_position(),
            Some(Coordinate::from((Column::LeftEdge, Row::Bottom)))
        );
        assert_eq!(definition.maybe_ubertip(), Some("Burns."));
        assert_eq!(definition.maybe_code(), Some(ObjectIdentity::new("AHfs")));
        assert_eq!(
            definition.maybe_morph_unit(),
            Some(ObjectIdentity::new("hfoo"))
        );
    }
}
