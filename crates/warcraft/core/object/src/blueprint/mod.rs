use crate::definition::ObjectDefinition;
use crate::text::ObjectText;
use domain_driven_design_core::layer::{DomainLayer, Layer};
use domain_driven_design_core::value_object::ValueObject;
use warcraft_core_grid::Coordinate;
use warcraft_core_identity::ObjectIdentity;
use warcraft_core_race::Race;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Default)]
pub struct ObjectBlueprint {
    pub identity: ObjectIdentity,
    pub names: Vec<String>,
    pub icons: Vec<String>,
    pub race: Option<Race>,
    pub definition: ObjectDefinition,
    pub text: ObjectText,
    pub default_button_position: Option<Coordinate>,
    pub default_research_button_position: Option<Coordinate>,
}

impl Layer for ObjectBlueprint {
    type Layer = DomainLayer;
}

impl ValueObject for ObjectBlueprint {}
