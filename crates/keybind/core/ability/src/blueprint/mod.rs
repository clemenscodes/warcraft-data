use crate::class::AbilityClass;
use crate::off_state::OffState;
use alloc::string::String;
use alloc::vec::Vec;
use domain_driven_design_application::layer::{DomainLayer, Layer};
use domain_driven_design_application::value_object::ValueObject;
use keybind_core_grid::Coordinate;
use keybind_core_identity::ObjectIdentity;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Default)]
pub struct AbilityBlueprint {
    pub maximum_level: usize,
    pub class: AbilityClass,
    pub default_button_position: Option<Coordinate>,
    pub default_research_button_position: Option<Coordinate>,
    pub ubertip: Option<String>,
    pub research_ubertip: Option<String>,
    pub code: Option<ObjectIdentity>,
    pub morph_unit: Option<ObjectIdentity>,
    pub counterparts: Vec<ObjectIdentity>,
    pub off_state: OffState,
}

impl Layer for AbilityBlueprint {
    type Layer = DomainLayer;
}

impl ValueObject for AbilityBlueprint {}
