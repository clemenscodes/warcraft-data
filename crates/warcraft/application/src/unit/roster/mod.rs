mod query;

use crate::unit::filter::mode_selection::ModeSelection;
use crate::unit::filter::{UnitFilter, UnitFilterBlueprint};
use crate::unit::listing::{UnitEntry, UnitListing};
use domain_driven_design_core::layer::{ApplicationLayer, Layer};
use domain_driven_design_core::read_model::ReadModel;
pub use query::UnitRosterQuery;
use std::collections::BTreeSet;
use warcraft_core_catalog::Catalog;
use warcraft_core_identity::ObjectIdentity;
use warcraft_core_object::Object;
use warcraft_core_race::Race;
use warcraft_core_unit::UnitMode;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Default)]
pub struct UnitRoster {
    entries: Vec<UnitEntry>,
}

impl Layer for UnitRoster {
    type Layer = ApplicationLayer;
}

impl ReadModel for UnitRoster {}

impl From<(&Catalog, UnitRosterQuery)> for UnitRoster {
    fn from((catalog, query): (&Catalog, UnitRosterQuery)) -> Self {
        let mut units: BTreeSet<ObjectIdentity> = BTreeSet::new();
        let mut entries: Vec<UnitEntry> = Vec::new();
        for mode in [UnitMode::Melee, UnitMode::Campaign] {
            for race in Race::RACES {
                let modes = ModeSelection::from(mode);
                let filter = UnitFilter::from(UnitFilterBlueprint {
                    visibility: query.visibility(),
                    ..UnitFilterBlueprint::from((race, modes))
                });
                let listing = UnitListing::from((catalog, &filter));
                let race_entries = listing.entries().iter().copied().filter(|entry| {
                    let object = catalog.maybe_object(entry.identity());
                    object.and_then(Object::maybe_race) == Some(race)
                });
                entries.extend(race_entries.filter(|entry| units.insert(entry.identity())));
            }
        }
        Self { entries }
    }
}

impl UnitRoster {
    pub fn entries(&self) -> &[UnitEntry] {
        &self.entries
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::unit::filter::visibility::{
        PlaceholderVisibility, UnitVisibility, VariantVisibility,
    };
    use warcraft_core_catalog::tests::fixture::catalog_factory;

    mod fixture {
        use super::*;

        pub(super) fn visibility_factory() -> UnitVisibility {
            UnitVisibility::from((
                PlaceholderVisibility::Visibility,
                VariantVisibility::Visibility,
            ))
        }
    }

    mod helper {
        use super::*;

        pub(super) fn list_units(catalog: &Catalog) -> Vec<ObjectIdentity> {
            let query = UnitRosterQuery::from(fixture::visibility_factory());
            let roster = UnitRoster::from((catalog, query));
            roster.entries().iter().map(UnitEntry::identity).collect()
        }
    }

    #[test]
    fn the_roster_contains_every_unit_of_every_race_and_mode_once() {
        let catalog = catalog_factory();

        let units = helper::list_units(&catalog);

        let unit_set = BTreeSet::from_iter(units.iter().copied());
        let race_entries = Race::RACES.into_iter().flat_map(|race| {
            let filter = UnitFilter::from(UnitFilterBlueprint {
                visibility: fixture::visibility_factory(),
                ..UnitFilterBlueprint::from((race, ModeSelection::EveryMode))
            });
            let listing = UnitListing::from((&catalog, &filter));
            listing.entries().to_vec()
        });
        let expectation: BTreeSet<ObjectIdentity> = race_entries
            .map(|entry| entry.identity())
            .collect();
        assert_eq!(unit_set.len(), units.len());
        assert_eq!(unit_set, expectation);
    }

    #[test]
    fn the_roster_lists_the_melee_units_before_the_campaign_and_each_in_the_order_of_the_races() {
        let catalog = catalog_factory();

        let units = helper::list_units(&catalog);

        let ranks: Vec<(bool, Option<usize>)> = units
            .iter()
            .map(|unit| {
                let object = catalog.maybe_object(*unit).unwrap();
                let mode = object.definition().maybe_unit().unwrap().mode();
                let race = object.maybe_race().unwrap();
                let race_rank = Race::RACES.iter().position(|candidate| *candidate == race);
                (mode == UnitMode::Campaign, race_rank)
            })
            .collect();
        let mut expectation = ranks.clone();
        expectation.sort();
        assert_eq!(ranks, expectation);
    }

    #[test]
    fn a_curated_roster_contains_a_canonical_unit_of_two_modes_once() {
        let catalog = catalog_factory();

        let roster = UnitRoster::from((&catalog, UnitRosterQuery::default()));

        let canonical_unit = ObjectIdentity::new("Hpal");
        let entries = roster.entries().iter();
        let unit_entries = entries.filter(|entry| entry.identity() == canonical_unit);
        assert_eq!(unit_entries.count(), 1);
    }
}
