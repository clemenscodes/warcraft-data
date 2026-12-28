pub mod class;
pub mod off_state;

use crate::catalog_destination::record::coordinate::Coordinate;
use class::AbilityClass;
use domain_driven_design_application::layer::{ApplicationLayer, Layer};
use extraction_core_record::objects::object::definition::ability;
use off_state::OffState;

pub const MAXIMUM_ABILITY_LEVEL: usize = ability::MAXIMUM_ABILITY_LEVEL;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Default)]
pub struct AbilityRecord {
    pub maximum_level: usize,
    pub class: AbilityClass,
    pub cooldowns: [u32; MAXIMUM_ABILITY_LEVEL],
    pub evasion_chances: [u16; MAXIMUM_ABILITY_LEVEL],
    pub default_button_position: Option<Coordinate>,
    pub default_research_button_position: Option<Coordinate>,
    pub ubertip: Option<String>,
    pub research_ubertip: Option<String>,
    pub code: Option<String>,
    pub morph_unit: Option<String>,
    pub off_state: OffState,
}

impl Layer for AbilityRecord {
    type Layer = ApplicationLayer;
}

impl From<ability::AbilityRecord> for AbilityRecord {
    fn from(record: ability::AbilityRecord) -> Self {
        let ability::AbilityRecord {
            maximum_level,
            class,
            cooldowns,
            evasion_chances,
            default_button_position,
            default_research_button_position,
            ubertip,
            research_ubertip,
            code,
            morph_unit,
            off_state,
        } = record;
        Self {
            maximum_level,
            class: AbilityClass::from(class),
            cooldowns: cooldowns.map(|cooldown| cooldown.millisecond_count()),
            evasion_chances: evasion_chances.map(|evasion_chance| evasion_chance.permille()),
            default_button_position: default_button_position.map(Coordinate::from),
            default_research_button_position: default_research_button_position
                .map(Coordinate::from),
            ubertip,
            research_ubertip,
            code: code.map(String::from),
            morph_unit: morph_unit.map(String::from),
            off_state: OffState::from(off_state),
        }
    }
}
