use crate::coordinate::Coordinate;
use domain_driven_design_application::layer::{ApplicationLayer, Layer};
use keybind_core_ability::{OffState, OffStateBlueprint};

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

impl From<OffStateRecord> for OffState {
    fn from(off_state_record: OffStateRecord) -> Self {
        let OffStateRecord {
            button_position,
            tip,
            ubertip,
            icon,
        } = off_state_record;
        Self::from(OffStateBlueprint {
            button_position: button_position.map(keybind_core_grid::Coordinate::from),
            tip,
            ubertip,
            icon,
        })
    }
}
