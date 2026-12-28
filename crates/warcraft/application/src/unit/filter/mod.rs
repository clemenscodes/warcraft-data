mod blueprint;
pub mod mode_selection;
mod race_selection;
pub mod search;
pub mod visibility;

use crate::unit::listing::UnitListing;
pub use blueprint::UnitFilterBlueprint;
use domain_driven_design_application::layer::{ApplicationLayer, Layer};
use domain_driven_design_application::query::Query;
pub use race_selection::RaceSelection;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct UnitFilter {
    blueprint: UnitFilterBlueprint,
}

impl Layer for UnitFilter {
    type Layer = ApplicationLayer;
}

impl Query for UnitFilter {
    type Output = UnitListing;
}

impl From<UnitFilterBlueprint> for UnitFilter {
    fn from(blueprint: UnitFilterBlueprint) -> Self {
        Self { blueprint }
    }
}

impl UnitFilter {
    pub(crate) fn blueprint(&self) -> &UnitFilterBlueprint {
        &self.blueprint
    }
}
