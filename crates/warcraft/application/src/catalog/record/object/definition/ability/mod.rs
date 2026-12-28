pub mod off_state;

use crate::ability::{AbilityClass, MAXIMUM_ABILITY_LEVEL};
use crate::grid::Coordinate;
use domain_driven_design_application::layer::{ApplicationLayer, Layer};
use off_state::OffStateRecord;
use warcraft_core_ability::{AbilityBlueprint, AbilityDefinition};
use warcraft_core_identity::ObjectIdentity;
use warcraft_core_quantity::{Chance, Cooldown};

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Default)]
pub struct AbilityRecord<'text> {
    pub maximum_level: usize,
    pub class: AbilityClass,
    pub cooldowns: [u32; MAXIMUM_ABILITY_LEVEL],
    pub evasion_chances: [u16; MAXIMUM_ABILITY_LEVEL],
    pub default_button_position: Option<Coordinate>,
    pub default_research_button_position: Option<Coordinate>,
    pub ubertip: Option<String>,
    pub research_ubertip: Option<String>,
    pub code: Option<&'text str>,
    pub morph_unit: Option<&'text str>,
    pub off_state: OffStateRecord,
}

impl Layer for AbilityRecord<'_> {
    type Layer = ApplicationLayer;
}

impl From<AbilityRecord<'static>> for AbilityDefinition {
    fn from(record: AbilityRecord<'static>) -> Self {
        let AbilityRecord {
            maximum_level,
            class,
            cooldowns,
            evasion_chances,
            default_button_position,
            ubertip,
            code,
            morph_unit,
            ..
        } = record;
        Self::from(AbilityBlueprint {
            maximum_level,
            class: warcraft_core_ability::AbilityClass::from(class),
            cooldowns: cooldowns.map(Cooldown::from),
            evasion_chances: evasion_chances.map(Chance::from),
            default_button_position: default_button_position
                .map(warcraft_core_grid::Coordinate::from),
            ubertip,
            code: code.map(ObjectIdentity::from),
            morph_unit: morph_unit.map(ObjectIdentity::from),
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::catalog::record::object::definition::ability::off_state::OffStateRecord;
    use crate::grid::{Column, Row};

    #[test]
    fn the_record_of_an_ability_converts_into_its_counterpart_of_the_core() {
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

        let counterpart = AbilityDefinition::from(record);

        let expectation = AbilityDefinition::from(AbilityBlueprint {
            maximum_level: 3,
            class: warcraft_core_ability::AbilityClass::Ultimate,
            cooldowns: [9000, 8000, 7000, 0, 0].map(Cooldown::from),
            evasion_chances: [100, 200, 300, 0, 0].map(Chance::from),
            default_button_position: "0,2".parse().ok(),
            ubertip: Some(String::from("Burns.")),
            code: Some(ObjectIdentity::from("AHfs")),
            morph_unit: Some(ObjectIdentity::from("hfoo")),
        });
        assert_eq!(counterpart, expectation);
    }
}
