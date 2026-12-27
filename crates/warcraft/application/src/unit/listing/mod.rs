mod entry;
mod group;
mod placeholder;
mod rank;
mod scope;

use crate::unit::Units;
use crate::unit::filter::UnitFilter;
use crate::unit::filter::search::text::SearchResult;
use crate::unit::filter::visibility::{PlaceholderVisibility, VariantVisibility};
use crate::unit::view::UnitView;
use domain_driven_design_core::layer::{ApplicationLayer, Layer};
use domain_driven_design_core::read_model::ReadModel;
pub use entry::UnitEntry;
pub use group::UnitGroup;
use placeholder::PlaceholderRule;
use rank::UnitRank;
use scope::UnitScope;
use std::collections::BTreeMap;
use warcraft_core_catalog::Catalog;
use warcraft_core_unit::UnitKind;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Default)]
pub struct UnitListing {
    entries: Vec<UnitEntry>,
    groups: Vec<UnitGroup>,
}

impl Layer for UnitListing {
    type Layer = ApplicationLayer;
}

impl ReadModel for UnitListing {}

impl FromIterator<UnitEntry> for UnitListing {
    fn from_iter<Entries: IntoIterator<Item = UnitEntry>>(entries: Entries) -> Self {
        let entries: Vec<UnitEntry> = entries.into_iter().collect();
        let mut kinds: Vec<UnitKind> = Vec::new();
        for kind in entries.iter().map(UnitEntry::kind) {
            if !kinds.contains(&kind) {
                kinds.push(kind);
            }
        }
        let groups = kinds
            .into_iter()
            .map(|kind| UnitGroup::from((kind, entries.as_slice())));
        let groups = groups.collect();
        Self { entries, groups }
    }
}

impl From<(&Catalog, &UnitFilter)> for UnitListing {
    fn from((catalog, filter): (&Catalog, &UnitFilter)) -> Self {
        let unit_scope = UnitScope::from(filter);
        let views = Self::select_views(catalog, filter, &unit_scope);
        let visible_views = match filter.blueprint().visibility.variant_visibility() {
            VariantVisibility::Concealment => Self::replace_variants(catalog, views),
            VariantVisibility::Visibility => views,
        };
        let ranks = visible_views.into_iter().map(|view| {
            let unit_rank = UnitRank::from((catalog, &unit_scope, view));
            (unit_rank, UnitEntry::from(view))
        });
        let ranks: BTreeMap<UnitRank<'_>, UnitEntry> = ranks.collect();
        ranks.into_values().collect()
    }
}

impl UnitListing {
    pub fn entries(&self) -> &[UnitEntry] {
        &self.entries
    }

    pub fn groups(&self) -> &[UnitGroup] {
        &self.groups
    }

    pub fn maybe_first_entry(&self) -> Option<UnitEntry> {
        self.entries.first().copied()
    }

    fn select_views<'catalog>(
        catalog: &'catalog Catalog,
        filter: &UnitFilter,
        unit_scope: &UnitScope<'_>,
    ) -> Vec<UnitView<'catalog>> {
        let blueprint = filter.blueprint();
        let placeholder_visibility = blueprint.visibility.placeholder_visibility();
        let placeholder_rule = PlaceholderRule::from(catalog);
        let views = catalog.objects().iter().filter_map(Units::maybe_view);
        let views = views
            .filter(|view| unit_scope.has_unit(*view))
            .filter(|view| {
                blueprint
                    .kind
                    .is_none_or(|kind| view.effective_kind() == kind)
            })
            .filter(|view| view.maybe_name().is_some_and(|name| !name.is_empty()));
        let mut results: BTreeMap<SearchResult, Vec<UnitView<'catalog>>> = BTreeMap::new();
        for view in views {
            let search_result = unit_scope.compare_unit(catalog, view);
            let has_visibility = search_result != SearchResult::Difference
                && (placeholder_visibility == PlaceholderVisibility::Visibility
                    || !placeholder_rule.has_placeholder(view));
            if has_visibility {
                results.entry(search_result).or_default().push(view);
            }
        }
        results.into_values().next().unwrap_or_default()
    }

    fn replace_variants<'catalog>(
        catalog: &'catalog Catalog,
        views: Vec<UnitView<'catalog>>,
    ) -> Vec<UnitView<'catalog>> {
        let canonical_objects = views.into_iter().filter_map(|view| {
            let canonical_unit = catalog.canonical_unit(view.identity());
            catalog.maybe_object(canonical_unit)
        });
        canonical_objects.filter_map(Units::maybe_view).collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::unit::filter::mode_selection::ModeSelection;
    use crate::unit::filter::search::SearchField;
    use crate::unit::filter::visibility::UnitVisibility;
    use crate::unit::filter::{RaceSelection, UnitFilterBlueprint};
    use warcraft_core_catalog::tests::fixture::catalog_factory;
    use warcraft_core_race::Race;
    use warcraft_core_unit::UnitMode;

    const MELEE: ModeSelection = ModeSelection::Mode {
        mode: UnitMode::Melee,
    };
    const CAMPAIGN: ModeSelection = ModeSelection::Mode {
        mode: UnitMode::Campaign,
    };

    mod fixture {
        use super::*;

        pub(super) fn search_blueprint_factory(search_text: &str) -> UnitFilterBlueprint {
            UnitFilterBlueprint {
                search_text: String::from(search_text),
                ..UnitFilterBlueprint::from((Race::Human, MELEE))
            }
        }
    }

    mod helper {
        use super::*;

        pub(super) fn filter_units(
            catalog: &Catalog,
            blueprint: UnitFilterBlueprint,
        ) -> Vec<&'static str> {
            let filter = UnitFilter::from(blueprint);
            let listing = UnitListing::from((catalog, &filter));
            let entries = listing.entries().iter();
            entries.map(|entry| entry.identity().text()).collect()
        }

        pub(super) fn filter_placeholders(race: Race) -> Vec<&'static str> {
            let visibility = UnitVisibility::from((
                PlaceholderVisibility::Visibility,
                VariantVisibility::Concealment,
            ));
            let blueprint = UnitFilterBlueprint {
                visibility,
                ..UnitFilterBlueprint::from((race, MELEE))
            };
            filter_units(&catalog_factory(), blueprint)
        }

        pub(super) fn filter_race_units(race: Race, modes: ModeSelection) -> Vec<&'static str> {
            let blueprint = UnitFilterBlueprint::from((race, modes));
            filter_units(&catalog_factory(), blueprint)
        }

        pub(super) fn search_units(search_text: &str) -> Vec<&'static str> {
            let blueprint = fixture::search_blueprint_factory(search_text);
            filter_units(&catalog_factory(), blueprint)
        }
    }

    #[test]
    fn every_mode_lists_the_units_of_each_mode() {
        let melee_units = helper::filter_race_units(Race::Neutral, MELEE);
        let campaign_units = helper::filter_race_units(Race::Neutral, CAMPAIGN);

        let units = helper::filter_race_units(Race::Neutral, ModeSelection::EveryMode);

        let mut expectation = [melee_units.as_slice(), campaign_units.as_slice()].concat();
        let mut units = units;
        expectation.sort();
        units.sort();
        assert_eq!(units, expectation);
        assert!(units.len() > melee_units.len());
    }

    #[test]
    fn a_selection_without_a_mode_lists_no_unit() {
        let units = helper::filter_race_units(Race::Human, ModeSelection::NoMode);

        assert!(units.is_empty());
    }

    #[test]
    fn the_melee_units_contain_no_unit_of_the_campaign() {
        let units = helper::filter_race_units(Race::Neutral, MELEE);

        assert!(units.contains(&"ngme"));
        assert!(!units.contains(&"nctl"));
        assert!(!units.contains(&"ncap"));
    }

    #[test]
    fn a_placeholder_and_a_structure_with_the_rally_command_alone_are_concealed() {
        let catalog = catalog_factory();
        let blueprint = UnitFilterBlueprint::from((Race::Neutral, ModeSelection::EveryMode));

        let units = helper::filter_units(&catalog, blueprint);

        assert!(!units.contains(&"nanc"));
        assert!(!units.contains(&"ndmg"));
        assert!(helper::filter_race_units(Race::Human, MELEE).contains(&"hbar"));
    }

    #[test]
    fn the_visibility_of_the_placeholders_adds_them_to_the_listed_units() {
        let catalog = catalog_factory();
        let blueprint = UnitFilterBlueprint::from((Race::Neutral, ModeSelection::EveryMode));
        let counterpart_units = helper::filter_units(&catalog, blueprint.clone());
        let visibility = UnitVisibility::from((
            PlaceholderVisibility::Visibility,
            VariantVisibility::Concealment,
        ));

        let units = helper::filter_units(
            &catalog,
            UnitFilterBlueprint {
                visibility,
                ..blueprint
            },
        );

        assert!(units.contains(&"nanc"));
        assert!(units.contains(&"ndmg"));
        assert!(counterpart_units.iter().all(|unit| units.contains(unit)));
    }

    #[test]
    fn a_canonical_unit_replaces_its_variants() {
        let orc_units = helper::filter_placeholders(Race::Orc);

        let human_units = helper::filter_placeholders(Race::Human);
        let neutral_units = helper::filter_placeholders(Race::Neutral);

        assert!(
            ["osw3", "osp4", "otbk"]
                .iter()
                .all(|unit| orc_units.contains(unit))
        );
        assert!(
            ["osw1", "osw2", "osp1", "ohun"]
                .iter()
                .all(|unit| !orc_units.contains(unit))
        );
        assert!(human_units.contains(&"hrtt") && !human_units.contains(&"hmtt"));
        assert!(human_units.contains(&"Hpal") && !human_units.contains(&"Huth"));
        assert!(
            ["Nalc", "Ntin"]
                .iter()
                .all(|unit| neutral_units.contains(unit))
        );
        assert!(
            ["Nal2", "Nalm", "Nrob"]
                .iter()
                .all(|unit| !neutral_units.contains(unit))
        );
    }

    #[test]
    fn the_visibility_of_the_variants_leaves_a_placeholder_concealed() {
        let catalog = catalog_factory();
        let blueprint = UnitFilterBlueprint::from((Race::Orc, MELEE));
        let [variant_blueprint, placeholder_blueprint] = [
            PlaceholderVisibility::Concealment,
            PlaceholderVisibility::Visibility,
        ]
        .map(|placeholder_visibility| UnitFilterBlueprint {
            visibility: UnitVisibility::from((
                placeholder_visibility,
                VariantVisibility::Visibility,
            )),
            ..blueprint.clone()
        });

        let units = helper::filter_units(&catalog, variant_blueprint);

        let unit_variants = helper::filter_units(&catalog, placeholder_blueprint);
        assert!(
            ["osw1", "osw2", "osw3"]
                .iter()
                .all(|unit| units.contains(unit))
        );
        assert!(!units.contains(&"ohun"));
        assert!(unit_variants.contains(&"ohun"));
    }

    #[test]
    fn the_soldiers_follow_their_level() {
        let filter = UnitFilter::from(UnitFilterBlueprint {
            kind: Some(UnitKind::Soldier),
            visibility: UnitVisibility::from((
                PlaceholderVisibility::Visibility,
                VariantVisibility::Concealment,
            )),
            ..UnitFilterBlueprint::from((Race::Human, MELEE))
        });

        let listing = UnitListing::from((&catalog_factory(), &filter));

        let entries = listing.entries().iter();
        let units: Vec<&str> = entries.map(|entry| entry.identity().text()).collect();
        assert_eq!(units, ["hphx", "hmil", "hfoo", "hmtm", "hrtt"]);
        assert_eq!(listing.groups().len(), 1);
    }

    #[test]
    fn the_structures_follow_their_upgrades() {
        let units = helper::filter_race_units(Race::Human, MELEE);

        let counterpart_units = helper::filter_race_units(Race::NightElf, MELEE);

        let mut structures = units.windows(2);
        let mut counterparts = counterpart_units.windows(2);
        assert!(structures.any(|units| units == ["htow", "hcas"]));
        assert!(!units.contains(&"hkee"));
        assert!(counterparts.any(|units| units == ["etol", "etoa"]));
    }

    #[test]
    fn a_search_lists_the_canonical_unit_of_a_variant() {
        let units = helper::search_units("osw1");

        assert!(units.contains(&"osw3"));
        assert!(!units.contains(&"osw1"));
    }

    #[test]
    fn a_search_lists_a_sold_unit_without_an_ability() {
        let units = helper::search_units("Ogre Mauler");

        assert_eq!(units, ["nogm"]);
    }

    #[test]
    fn a_search_lists_the_units_of_every_mode() {
        let units = helper::search_units("Corrupted Ancient");

        assert_eq!(units, ["ncap", "ncaw"]);
    }

    #[test]
    fn a_similarity_is_listed_without_a_containment_alone() {
        let units = helper::search_units("ftmn");

        let counterpart_units = helper::search_units("foot");
        assert_eq!(units, ["hfoo"]);
        assert_eq!(counterpart_units, ["hfoo"]);
        assert!(helper::search_units("zzzzq").is_empty());
    }

    #[test]
    fn a_search_for_an_ability_lists_its_units_by_name_and_identity() {
        let catalog = catalog_factory();

        let searches = ["Slow", "ACsw"].map(|search_text| {
            let blueprint = UnitFilterBlueprint {
                search_field: SearchField::Ability,
                ..fixture::search_blueprint_factory(search_text)
            };
            helper::filter_units(&catalog, blueprint)
        });

        assert!(searches.iter().all(|units| units.contains(&"ndrs")));
        assert!(searches.iter().all(|units| !units.contains(&"hfoo")));
    }

    #[test]
    fn a_search_for_a_name_ignores_the_abilities() {
        let units = helper::search_units("Slow");

        assert!(!units.contains(&"ndrs"));
        assert!(helper::search_units("Footman").contains(&"hfoo"));
    }

    #[test]
    fn a_blank_search_lists_the_units_of_every_race() {
        let units = helper::search_units("   ");

        assert!(
            ["hfoo", "opeo", "nctl"]
                .iter()
                .all(|unit| units.contains(unit))
        );
    }

    #[test]
    fn the_races_of_a_search_narrow_its_units() {
        let catalog = catalog_factory();
        let blueprint = fixture::search_blueprint_factory("a");
        let human_blueprint = UnitFilterBlueprint {
            search_races: RaceSelection::from(Race::Human),
            ..blueprint.clone()
        };

        let human_units = helper::filter_units(&catalog, human_blueprint);

        let units = helper::filter_units(&catalog, blueprint);
        assert!(!human_units.is_empty());
        assert!(human_units.len() < units.len());
        assert!(human_units.iter().all(|unit| units.contains(unit)));
    }

    #[test]
    fn the_groups_contain_every_entry_once_under_its_own_kind() {
        let catalog = catalog_factory();
        let filter = UnitFilter::from(fixture::search_blueprint_factory("a"));

        let listing = UnitListing::from((&catalog, &filter));

        let groups = listing.groups();
        let mut kinds: Vec<UnitKind> = groups.iter().map(UnitGroup::kind).collect();
        let entry_count: usize = groups.iter().map(|group| group.entries().len()).sum();
        let group_count = kinds.len();
        kinds.sort();
        kinds.dedup();
        assert_eq!(kinds.len(), group_count);
        assert_eq!(entry_count, listing.entries().len());
        assert!(groups.iter().all(|group| {
            let mut entries = group.entries().iter();
            !group.entries().is_empty() && entries.all(|entry| entry.kind() == group.kind())
        }));
    }

    #[test]
    fn the_first_entry_belongs_to_the_first_group() {
        let filter = UnitFilter::from(UnitFilterBlueprint::from((Race::Human, MELEE)));

        let listing = UnitListing::from((&catalog_factory(), &filter));

        let first_entry = listing.maybe_first_entry().unwrap();
        let first_group = listing.groups().first().unwrap();
        assert_eq!(first_group.entries().first(), Some(&first_entry));
        assert_eq!(first_entry.kind(), UnitKind::Hero);
    }
}
