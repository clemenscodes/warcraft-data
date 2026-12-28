use crate::definition::ObjectDefinition;
use crate::text::ObjectText;
use alloc::string::String;
use alloc::vec::Vec;
use domain_driven_design_application::layer::{DomainLayer, Layer};
use domain_driven_design_application::value_object::ValueObject;
use keybind_core_grid::Coordinate;
use keybind_core_identity::ObjectIdentity;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Default)]
pub struct ObjectBlueprint {
    pub identity: ObjectIdentity,
    pub names: Vec<String>,
    pub icons: Vec<String>,
    pub definition: ObjectDefinition,
    pub text: ObjectText,
    pub default_button_position: Option<Coordinate>,
    pub default_research_button_position: Option<Coordinate>,
}

impl Layer for ObjectBlueprint {
    type Layer = DomainLayer;
}

impl ValueObject for ObjectBlueprint {}
