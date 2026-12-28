use crate::grid::Coordinate;
use domain_driven_design_application::layer::{ApplicationLayer, Layer};

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Default)]
pub struct OffStateRecord {
    pub button_position: Option<Coordinate>,
    pub tip: Option<String>,
    pub ubertip: Option<String>,
    pub icon: Option<String>,
}

impl Layer for OffStateRecord {
    type Layer = ApplicationLayer;
}
