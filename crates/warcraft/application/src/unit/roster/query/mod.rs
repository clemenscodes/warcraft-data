use super::UnitRoster;
use crate::unit::filter::visibility::UnitVisibility;
use domain_driven_design_application::layer::{ApplicationLayer, Layer};
use domain_driven_design_application::query::Query;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Copy, Default)]
pub struct UnitRosterQuery {
    visibility: UnitVisibility,
}

impl Layer for UnitRosterQuery {
    type Layer = ApplicationLayer;
}

impl Query for UnitRosterQuery {
    type Output = UnitRoster;
}

impl From<UnitVisibility> for UnitRosterQuery {
    fn from(visibility: UnitVisibility) -> Self {
        Self { visibility }
    }
}

impl UnitRosterQuery {
    pub(super) fn visibility(&self) -> UnitVisibility {
        self.visibility
    }
}
