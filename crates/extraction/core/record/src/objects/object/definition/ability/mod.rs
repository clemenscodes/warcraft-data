mod class;
mod off_state;

use crate::coordinate::Coordinate;
use crate::identity::RecordIdentity;
use crate::quantity::{Chance, Cooldown};
use alloc::string::String;
pub use class::AbilityClass;
use domain_driven_design_application::layer::{DomainLayer, Layer};
use domain_driven_design_application::value_object::ValueObject;
pub use off_state::OffState;

pub const MAXIMUM_ABILITY_LEVEL: usize = 5;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Default)]
pub struct AbilityRecord {
    pub maximum_level: usize,
    pub class: AbilityClass,
    pub cooldowns: [Cooldown; MAXIMUM_ABILITY_LEVEL],
    pub evasion_chances: [Chance; MAXIMUM_ABILITY_LEVEL],
    pub default_button_position: Option<Coordinate>,
    pub default_research_button_position: Option<Coordinate>,
    pub ubertip: Option<String>,
    pub research_ubertip: Option<String>,
    pub code: Option<RecordIdentity>,
    pub morph_unit: Option<RecordIdentity>,
    pub off_state: OffState,
}

impl Layer for AbilityRecord {
    type Layer = DomainLayer;
}

impl ValueObject for AbilityRecord {}
