mod combat;
pub mod default_unit;
mod definition;
pub mod editor;
pub mod filter;
mod hero;
mod kind;
pub mod listing;
mod mode;
mod primary_attribute;
mod regeneration_type;
pub mod roster;
mod specialty;
pub mod statistics;
mod view;

use crate::ability::{Abilities, AbilityView};
use crate::catalog::Catalog;
use crate::command::{CommandView, Commands};
use crate::identity::ObjectIdentity;
use crate::object::Object;
use crate::statistics::{Evasion, UnitStatistics, UnitStatisticsBlueprint};
pub use combat::UnitCombat;
use default_unit::{DefaultUnit, DefaultUnitQuery};
pub use definition::UnitDefinition;
use domain_driven_design_application::application_service::ApplicationService;
use domain_driven_design_application::layer::{ApplicationLayer, Layer};
use domain_driven_design_application::query::SynchronousQueryHandler;
use filter::UnitFilter;
pub use hero::HeroAttributes;
pub use kind::UnitKind;
use listing::UnitListing;
pub use mode::UnitMode;
pub use primary_attribute::PrimaryAttribute;
pub use regeneration_type::RegenerationType;
use roster::{UnitRoster, UnitRosterQuery};
pub use specialty::UnitSpecialty;
use statistics::{UnitStatisticsError, UnitStatisticsQuery};
pub use view::UnitView;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Default)]
pub struct Units {
    catalog: Catalog,
}

impl Layer for Units {
    type Layer = ApplicationLayer;
}

impl ApplicationService for Units {}

impl From<Catalog> for Units {
    fn from(catalog: Catalog) -> Self {
        Self { catalog }
    }
}

impl Units {
    pub fn maybe_unit(&self, unit: ObjectIdentity) -> Option<UnitView<'_>> {
        let object = self.catalog.maybe_object(unit);
        object.and_then(Self::maybe_view)
    }

    pub fn maybe_canonical_unit(&self, unit: ObjectIdentity) -> Option<UnitView<'_>> {
        let canonical_unit = self.catalog.canonical_unit(unit);
        self.maybe_unit(canonical_unit)
    }

    pub fn list_units(&self) -> impl Iterator<Item = UnitView<'_>> {
        self.catalog.objects().filter_map(Self::maybe_view)
    }

    pub fn list_variants(&self, unit: ObjectIdentity) -> impl Iterator<Item = UnitView<'_>> {
        let variants = self.catalog.unit_variants(unit);
        variants.filter_map(|variant| self.maybe_unit(variant))
    }

    pub fn list_abilities(&self, unit: ObjectIdentity) -> impl Iterator<Item = AbilityView<'_>> {
        let views = self.maybe_unit(unit).into_iter();
        let abilities = views.flat_map(|view| view.abilities().chain(view.hero_abilities()));
        let objects = abilities.filter_map(|ability| self.catalog.maybe_object(ability));
        objects.filter_map(Abilities::maybe_view)
    }

    pub fn list_commands(&self, unit: ObjectIdentity) -> impl Iterator<Item = CommandView<'_>> {
        let commands = self.catalog.command_card(unit);
        let objects = commands.filter_map(|command| self.catalog.maybe_object(command));
        objects.filter_map(Commands::maybe_view)
    }

    pub(crate) fn maybe_view(object: Object<'_>) -> Option<UnitView<'_>> {
        let definition = object.definition().maybe_unit();
        definition.map(|definition| UnitView::from((object, definition)))
    }
}

impl SynchronousQueryHandler<UnitFilter> for Units {
    fn resolve_query(&self, query: UnitFilter) -> UnitListing {
        UnitListing::from((&self.catalog, &query))
    }
}

impl SynchronousQueryHandler<UnitRosterQuery> for Units {
    fn resolve_query(&self, query: UnitRosterQuery) -> UnitRoster {
        UnitRoster::from((&self.catalog, query))
    }
}

impl SynchronousQueryHandler<DefaultUnitQuery> for Units {
    fn resolve_query(&self, query: DefaultUnitQuery) -> DefaultUnit {
        DefaultUnit::from((&self.catalog, query))
    }
}

impl SynchronousQueryHandler<UnitStatisticsQuery> for Units {
    fn resolve_query(
        &self,
        query: UnitStatisticsQuery,
    ) -> Result<UnitStatistics, UnitStatisticsError> {
        let unit = query.unit();
        let definition = self.catalog.maybe_unit(unit);
        let definition = definition.ok_or(UnitStatisticsError::from(unit));
        definition.map(|definition| {
            let evasion_chance = self.catalog.resolve_evasion_chance(unit);
            UnitStatistics::from(UnitStatisticsBlueprint {
                combat: definition.combat(),
                hero_attributes: definition.maybe_hero_attributes(),
                hero_level: query.hero_level(),
                evasion: Evasion::from(f32::from(evasion_chance)),
                gameplay_constants: self.catalog.gameplay_constants(),
            })
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::catalog::tests::fixture::catalog_factory;
    use crate::race::Race;
    use crate::unit::filter::UnitFilterBlueprint;
    use crate::unit::filter::mode_selection::ModeSelection;

    mod helper {
        use super::*;

        pub(super) fn list_variants(unit: &'static str) -> Vec<&'static str> {
            let units = Units::from(catalog_factory());
            let variants = units.list_variants(ObjectIdentity::new(unit));
            variants.map(|variant| variant.identity().text()).collect()
        }

        pub(super) fn maybe_canonical_unit(unit: &'static str) -> Option<&'static str> {
            let units = Units::from(catalog_factory());
            let canonical_unit = units.maybe_canonical_unit(ObjectIdentity::new(unit));
            canonical_unit.map(|unit| unit.identity().text())
        }

        pub(super) fn resolve_query_statistics(
            unit: &'static str,
            hero_level: u32,
        ) -> UnitStatistics {
            let units = Units::from(catalog_factory());
            let query = UnitStatisticsQuery::from((ObjectIdentity::new(unit), hero_level));
            units.resolve_query(query).unwrap()
        }
    }

    #[test]
    fn a_unit_is_read_by_its_identity_and_an_ability_is_none() {
        let units = Units::from(catalog_factory());

        let unit = units.maybe_unit(ObjectIdentity::new("hpea"));

        assert_eq!(unit.unwrap().display_name(), "Peasant");
        assert_eq!(units.maybe_unit(ObjectIdentity::new("AHtb")), None);
        assert_eq!(units.maybe_unit(ObjectIdentity::new("none")), None);
    }

    #[test]
    fn the_list_of_the_units_contains_no_object_of_another_kind() {
        let catalog = catalog_factory();
        let units = Units::from(catalog.clone());

        let unit_count = units.list_units().count();

        let objects = catalog.objects();
        let expectation = objects.filter(|object| object.definition().maybe_unit().is_some());
        assert_eq!(unit_count, expectation.count());
    }

    #[test]
    fn the_variants_of_a_unit_rise_to_its_canonical_unit() {
        let variants = helper::list_variants("osw1");

        assert_eq!(variants, ["osw1", "osw2", "osw3"]);
        assert_eq!(
            helper::list_variants("nqb1"),
            ["nqb1", "nqb2", "nqb3", "nqb4"]
        );
        assert_eq!(
            helper::list_variants("ncg1"),
            ["ncg1", "ncg2", "ncg3", "ncgb"]
        );
        assert_eq!(helper::list_variants("ucsB"), ["ucsB", "ucsC"]);
        assert!(helper::list_variants("hfoo").is_empty());
        assert!(helper::list_variants("Rguv").is_empty());
    }

    #[test]
    fn a_canonical_unit_is_the_strongest_the_upgraded_or_the_produced_one() {
        let units = [
            "osw1", "osp1", "ohun", "hmtt", "ucs1", "Nal2", "Nrob", "Huth", "hfoo",
        ];

        let canonical_units = units.map(helper::maybe_canonical_unit);

        let expectation = [
            "osw3", "osp4", "otbk", "hrtt", "ucs3", "Nalc", "Ntin", "Hpal", "hfoo",
        ];
        assert_eq!(canonical_units, expectation.map(Some));
        assert_eq!(helper::maybe_canonical_unit("none"), None);
    }

    #[test]
    fn the_abilities_of_a_hero_contain_its_hero_abilities_and_no_unknown_one() {
        let units = Units::from(catalog_factory());

        let abilities = units.list_abilities(ObjectIdentity::new("Hpal"));

        let abilities: Vec<&str> = abilities.map(|ability| ability.identity().text()).collect();
        assert_eq!(abilities, ["AInv", "AHhb", "AHds", "AHre", "AHad"]);
        assert_eq!(units.list_abilities(ObjectIdentity::new("none")).count(), 0);
    }

    #[test]
    fn a_worker_has_the_commands_of_its_command_card() {
        let catalog = catalog_factory();
        let worker = ObjectIdentity::new("hpea");
        let units = Units::from(catalog.clone());

        let commands = units.list_commands(worker);

        let commands: Vec<ObjectIdentity> = commands.map(|command| command.identity()).collect();
        assert!(catalog.command_card(worker).eq(commands.iter().copied()));
        assert!(commands.contains(&ObjectIdentity::new("CmdMove")));
    }

    #[test]
    fn every_query_is_resolved_against_the_catalog() {
        let catalog = catalog_factory();
        let units = Units::from(catalog.clone());
        let modes = ModeSelection::default();
        let filter = UnitFilter::from(UnitFilterBlueprint::from((Race::Human, modes)));

        let listing = units.resolve_query(filter);

        let default_unit = units.resolve_query(DefaultUnitQuery::from((Race::Human, modes)));
        let roster = units.resolve_query(UnitRosterQuery::default());
        assert_eq!(default_unit.maybe_entry(), listing.maybe_first_entry());
        assert_eq!(
            roster,
            UnitRoster::from((&catalog, UnitRosterQuery::default()))
        );
    }

    #[test]
    fn the_statistics_of_a_unit_follow_from_its_combat_and_its_evasion() {
        let unit_statistics = helper::resolve_query_statistics("hfoo", 1);

        let hero_statistics = helper::resolve_query_statistics("Edem", 1);

        assert_eq!(unit_statistics.evasion(), Evasion::from(0.0));
        assert!(unit_statistics.maybe_hero().is_none());
        assert!(hero_statistics.evasion() > Evasion::from(0.0));
        assert!(hero_statistics.maybe_hero().is_some());
    }

    #[test]
    fn a_hero_gains_hit_points_with_its_level() {
        let hero_statistics = helper::resolve_query_statistics("Hpal", 10);

        let counterpart = helper::resolve_query_statistics("Hpal", 1);

        assert!(hero_statistics.hit_points() > counterpart.hit_points());
    }

    #[test]
    fn the_statistics_of_an_unknown_unit_are_an_error() {
        let units = Units::from(catalog_factory());
        let unit = ObjectIdentity::new("none");

        let statistics = units.resolve_query(UnitStatisticsQuery::from((unit, 1)));

        assert_eq!(statistics, Err(UnitStatisticsError::from(unit)));
    }
}
