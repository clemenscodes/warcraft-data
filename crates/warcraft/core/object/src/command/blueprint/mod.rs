use alloc::string::String;
use domain_driven_design_application::layer::{DomainLayer, Layer};
use domain_driven_design_application::value_object::ValueObject;
use warcraft_core_grid::Coordinate;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Default)]
pub struct CommandBlueprint {
    pub default_button_position: Option<Coordinate>,
    pub tip: Option<String>,
    pub ubertip: Option<String>,
}

impl Layer for CommandBlueprint {
    type Layer = DomainLayer;
}

impl ValueObject for CommandBlueprint {}
