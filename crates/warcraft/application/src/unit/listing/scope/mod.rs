use crate::unit::filter::mode_selection::ModeSelection;
use crate::unit::filter::search::SearchField;
use crate::unit::filter::search::text::{SearchResult, SearchText};
use crate::unit::filter::{RaceSelection, UnitFilter};
use crate::unit::view::UnitView;
use domain_driven_design_core::layer::{ApplicationLayer, Layer};
use warcraft_core_catalog::Catalog;
use warcraft_core_race::Race;
use warcraft_core_unit::{UnitKind, UnitMode};

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub(super) enum UnitScope<'filter> {
    Browser {
        race: Race,
        modes: ModeSelection,
    },
    Search {
        races: &'filter RaceSelection,
        search_field: SearchField,
        search_text: SearchText,
    },
}

impl Layer for UnitScope<'_> {
    type Layer = ApplicationLayer;
}

impl<'filter> From<&'filter UnitFilter> for UnitScope<'filter> {
    fn from(filter: &'filter UnitFilter) -> Self {
        let blueprint = filter.blueprint();
        if blueprint.search_text.is_empty() {
            Self::Browser {
                race: blueprint.race,
                modes: blueprint.modes,
            }
        } else {
            Self::Search {
                races: &blueprint.search_races,
                search_field: blueprint.search_field,
                search_text: SearchText::from(blueprint.search_text.as_str()),
            }
        }
    }
}

impl UnitScope<'_> {
    pub(super) fn has_unit(&self, view: UnitView<'_>) -> bool {
        let race = view.maybe_race();
        let definition = view.definition();
        match self {
            Self::Browser {
                race: selected_race,
                modes,
            } => race == Some(*selected_race) && modes.has_unit(definition),
            Self::Search { races, .. } => {
                races.has_race(race) && ModeSelection::EveryMode.has_unit(definition)
            }
        }
    }

    pub(super) fn compare_unit(&self, catalog: &Catalog, view: UnitView<'_>) -> SearchResult {
        let identity = view.identity();
        match self {
            Self::Browser { .. } => SearchResult::Containment,
            Self::Search {
                search_field,
                search_text,
                ..
            } => match search_field {
                SearchField::UnitName => {
                    let name_text = catalog.maybe_name_text(identity).unwrap_or_default();
                    search_text.compare_name(identity, name_text)
                }
                SearchField::Ability => {
                    let ability_text = catalog.maybe_ability_text(identity).unwrap_or_default();
                    search_text.compare_abilities(ability_text)
                }
            },
        }
    }

    pub(super) fn compute_priority(&self, kind: UnitKind, mode: UnitMode) -> u8 {
        match self {
            Self::Browser { .. } => kind.category_priority(),
            Self::Search { .. } => kind.compute_search_priority(mode),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::unit::filter::UnitFilterBlueprint;

    mod fixture {
        use super::*;

        pub(super) fn filter_factory(search_text: &str) -> UnitFilter {
            let modes = ModeSelection::from(UnitMode::Melee);
            UnitFilter::from(UnitFilterBlueprint {
                search_text: String::from(search_text),
                ..UnitFilterBlueprint::from((Race::Human, modes))
            })
        }
    }

    #[test]
    fn the_kind_alone_decides_the_priority_in_the_browser() {
        let filter = fixture::filter_factory("");
        let kinds = [
            UnitKind::Hero,
            UnitKind::Structure,
            UnitKind::Worker,
            UnitKind::Soldier,
        ];

        let unit_scope = UnitScope::from(&filter);

        let priorities = kinds.map(|kind| unit_scope.compute_priority(kind, UnitMode::Campaign));
        let mut expectation = priorities;
        expectation.sort();
        assert_eq!(priorities, expectation);
        assert_eq!(
            priorities,
            kinds.map(|kind| unit_scope.compute_priority(kind, UnitMode::Melee))
        );
    }

    #[test]
    fn a_search_lists_every_unit_of_the_campaign_after_the_melee_units() {
        let filter = fixture::filter_factory("a");

        let unit_scope = UnitScope::from(&filter);

        let melee_priority = unit_scope.compute_priority(UnitKind::Soldier, UnitMode::Melee);
        let campaign_priority = unit_scope.compute_priority(UnitKind::Hero, UnitMode::Campaign);
        assert!(melee_priority < campaign_priority);
    }
}
