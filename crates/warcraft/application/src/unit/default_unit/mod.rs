mod query;

use crate::catalog::Catalog;
use crate::unit::filter::{UnitFilter, UnitFilterBlueprint};
use crate::unit::listing::{UnitEntry, UnitListing};
use domain_driven_design_application::layer::{ApplicationLayer, Layer};
use domain_driven_design_application::read_model::ReadModel;
pub use query::DefaultUnitQuery;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Copy, Default)]
pub struct DefaultUnit {
    entry: Option<UnitEntry>,
}

impl Layer for DefaultUnit {
    type Layer = ApplicationLayer;
}

impl ReadModel for DefaultUnit {}

impl From<(&Catalog, DefaultUnitQuery)> for DefaultUnit {
    fn from((catalog, query): (&Catalog, DefaultUnitQuery)) -> Self {
        let blueprint = UnitFilterBlueprint::from((query.race(), query.modes()));
        let filter = UnitFilter::from(blueprint);
        let listing = UnitListing::from((catalog, &filter));
        let entry = listing.maybe_first_entry();
        Self { entry }
    }
}

impl DefaultUnit {
    pub fn maybe_entry(&self) -> Option<UnitEntry> {
        self.entry
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::catalog::tests::fixture::catalog_factory;
    use crate::race::Race;
    use crate::unit::filter::mode_selection::ModeSelection;

    #[test]
    fn every_race_has_a_default_unit() {
        let catalog = catalog_factory();
        let modes = ModeSelection::default();

        let default_units = Race::RACES
            .map(|race| DefaultUnit::from((&catalog, DefaultUnitQuery::from((race, modes)))));

        assert!(
            default_units
                .iter()
                .all(|unit| unit.maybe_entry().is_some())
        );
    }

    #[test]
    fn a_selection_without_a_mode_has_no_default_unit() {
        let catalog = catalog_factory();
        let query = DefaultUnitQuery::from((Race::Human, ModeSelection::NoMode));

        let default_unit = DefaultUnit::from((&catalog, query));

        assert_eq!(default_unit.maybe_entry(), None);
    }
}
