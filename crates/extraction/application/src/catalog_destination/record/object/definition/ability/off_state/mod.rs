use crate::catalog_destination::record::coordinate::Coordinate;
use domain_driven_design_application::layer::{ApplicationLayer, Layer};
use extraction_core_record::objects::object::definition::ability;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Default)]
pub struct OffState {
    pub button_position: Option<Coordinate>,
    pub tip: Option<String>,
    pub ubertip: Option<String>,
    pub icon: Option<String>,
}

impl Layer for OffState {
    type Layer = ApplicationLayer;
}

impl From<ability::OffState> for OffState {
    fn from(record: ability::OffState) -> Self {
        let ability::OffState {
            button_position,
            tip,
            ubertip,
            icon,
        } = record;
        Self {
            button_position: button_position.map(Coordinate::from),
            tip,
            ubertip,
            icon,
        }
    }
}
