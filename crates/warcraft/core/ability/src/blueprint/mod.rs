use crate::MAXIMUM_ABILITY_LEVEL;
use crate::class::AbilityClass;
use crate::off_state::OffState;
use domain_driven_design_core::layer::{DomainLayer, Layer};
use domain_driven_design_core::value_object::ValueObject;
use warcraft_core_grid::Coordinate;
use warcraft_core_identity::ObjectIdentity;
use warcraft_core_quantity::{Chance, Cooldown};

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Default)]
pub struct AbilityBlueprint {
    pub maximum_level: usize,
    pub class: AbilityClass,
    pub cooldowns: [Cooldown; MAXIMUM_ABILITY_LEVEL],
    pub evasion_chances: [Chance; MAXIMUM_ABILITY_LEVEL],
    pub default_button_position: Option<Coordinate>,
    pub default_research_button_position: Option<Coordinate>,
    pub ubertip: Option<String>,
    pub research_ubertip: Option<String>,
    pub code: Option<ObjectIdentity>,
    pub morph_unit: Option<ObjectIdentity>,
    pub off_state: OffState,
}

impl Layer for AbilityBlueprint {
    type Layer = DomainLayer;
}

impl ValueObject for AbilityBlueprint {}
