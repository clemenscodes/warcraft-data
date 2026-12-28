pub mod definition;

use crate::coordinate::Coordinate;
use crate::race::Race;
use alloc::string::String;
use alloc::vec::Vec;
use definition::DefinitionRecord;
use domain_driven_design_application::layer::{DomainLayer, Layer};
use domain_driven_design_application::value_object::ValueObject;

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
