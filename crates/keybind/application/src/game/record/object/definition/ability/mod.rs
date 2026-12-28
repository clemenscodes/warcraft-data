mod class;
mod off_state;

use crate::coordinate::Coordinate;
use crate::identity::ObjectIdentity;
pub use class::AbilityClass;
use domain_driven_design_application::layer::{ApplicationLayer, Layer};
use keybind_core_ability::{AbilityBlueprint, AbilityDefinition, OffState};
pub use off_state::OffStateRecord;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Default)]
pub struct AbilityRecord {
    pub maximum_level: usize,
    pub class: AbilityClass,
    pub default_button_position: Option<Coordinate>,
    pub default_research_button_position: Option<Coordinate>,
    pub ubertip: Option<String>,
    pub research_ubertip: Option<String>,
    pub code: Option<ObjectIdentity>,
    pub morph_unit: Option<ObjectIdentity>,
    pub counterparts: Vec<ObjectIdentity>,
    pub off_state: OffStateRecord,
}

impl Layer for AbilityRecord {
    type Layer = ApplicationLayer;
}

impl From<AbilityRecord> for AbilityDefinition {
    fn from(ability_record: AbilityRecord) -> Self {
        let AbilityRecord {
            maximum_level,
            class,
            default_button_position,
            default_research_button_position,
            ubertip,
            research_ubertip,
            code,
            morph_unit,
            counterparts,
            off_state,
        } = ability_record;
        let counterparts = counterparts
            .into_iter()
            .map(keybind_core_identity::ObjectIdentity::from);
        Self::from(AbilityBlueprint {
            maximum_level,
            class: keybind_core_ability::AbilityClass::from(class),
            default_button_position: default_button_position
                .map(keybind_core_grid::Coordinate::from),
            default_research_button_position: default_research_button_position
                .map(keybind_core_grid::Coordinate::from),
            ubertip,
            research_ubertip,
            code: code.map(keybind_core_identity::ObjectIdentity::from),
            morph_unit: morph_unit.map(keybind_core_identity::ObjectIdentity::from),
            counterparts: counterparts.collect(),
            off_state: OffState::from(off_state),
        })
    }
}
