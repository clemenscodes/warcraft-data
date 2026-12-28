use alloc::string::String;
use domain_driven_design_application::layer::{DomainLayer, Layer};
use domain_driven_design_application::value_object::ValueObject;
use keybind_core_grid::Coordinate;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Default)]
pub struct OffStateBlueprint {
    pub button_position: Option<Coordinate>,
    pub tip: Option<String>,
    pub ubertip: Option<String>,
    pub icon: Option<String>,
}

impl Layer for OffStateBlueprint {
    type Layer = DomainLayer;
}

impl ValueObject for OffStateBlueprint {}
