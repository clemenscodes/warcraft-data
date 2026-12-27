pub mod definition;

use definition::DefinitionRecord;
use domain_driven_design_core::layer::{DomainLayer, Layer};
use domain_driven_design_core::value_object::ValueObject;
use warcraft_core_grid::Coordinate;
use warcraft_core_race::Race;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct ObjectRecord {
    pub names: Vec<String>,
    pub icons: Vec<String>,
    pub race: Option<Race>,
    pub definition: DefinitionRecord,
    pub tips: Vec<String>,
    pub ubertips: Vec<String>,
    pub off_tip: Option<String>,
    pub off_ubertip: Option<String>,
    pub default_button_position: Option<Coordinate>,
    pub default_research_button_position: Option<Coordinate>,
}

impl Layer for ObjectRecord {
    type Layer = DomainLayer;
}

impl ValueObject for ObjectRecord {}
