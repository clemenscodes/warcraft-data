use super::DefaultUnit;
use crate::race::Race;
use crate::unit::filter::mode_selection::ModeSelection;
use domain_driven_design_application::layer::{ApplicationLayer, Layer};
use domain_driven_design_application::query::Query;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Copy)]
pub struct DefaultUnitQuery {
    race: Race,
    modes: ModeSelection,
}

impl Layer for DefaultUnitQuery {
    type Layer = ApplicationLayer;
}

impl Query for DefaultUnitQuery {
    type Output = DefaultUnit;
}

impl From<(Race, ModeSelection)> for DefaultUnitQuery {
    fn from((race, modes): (Race, ModeSelection)) -> Self {
        Self { race, modes }
    }
}

impl DefaultUnitQuery {
    pub(super) fn race(&self) -> Race {
        self.race
    }

    pub(super) fn modes(&self) -> ModeSelection {
        self.modes
    }
}
