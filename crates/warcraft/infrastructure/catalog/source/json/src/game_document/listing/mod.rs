#[cfg(test)]
mod tests {
    use crate::CatalogSource;
    use domain_driven_design_application::query::SynchronousQueryHandler;
    use warcraft_application::catalog::Catalog;
    use warcraft_application::catalog::source::CatalogSource as _;
    use warcraft_application::race::Race;
    use warcraft_application::unit::Units;
    use warcraft_application::unit::filter::mode_selection::ModeSelection;
    use warcraft_application::unit::filter::search::SearchField;
    use warcraft_application::unit::filter::visibility::{
        PlaceholderVisibility, UnitVisibility, VariantVisibility,
    };
    use warcraft_application::unit::filter::{UnitFilter, UnitFilterBlueprint};
    use warcraft_application::unit::{UnitKind, UnitMode};

    const RALLY_COMMAND_STRUCTURES: [&str; 7] = [
        "ndmg", "ndke", "ndkw", "ndrb", "ndh3", "ndh4", "nheb",
    ];

    mod fixture {
        use super::*;

        pub(super) fn catalog_factory() -> Catalog {
            let record = CatalogSource::from(()).try_read_catalog().unwrap();
            Catalog::from(record)
        }

        pub(super) fn units_factory() -> Units {
            Units::from(catalog_factory())
        }
    }

    mod helper {
        use super::*;

        pub(super) fn filter_units(
            service: &Units,
            blueprint: UnitFilterBlueprint,
        ) -> Vec<&'static str> {
            let listing = service.resolve_query(UnitFilter::from(blueprint));
            let entries = listing.entries().iter();
            entries.map(|entry| entry.identity().text()).collect()
        }

        pub(super) fn filter_race_units(
            service: &Units,
            race: Race,
            mode: UnitMode,
        ) -> Vec<&'static str> {
            let modes = ModeSelection::from(mode);
            filter_units(service, UnitFilterBlueprint::from((race, modes)))
        }

        pub(super) fn filter_placeholders(service: &Units, mode: UnitMode) -> Vec<&'static str> {
            let modes = ModeSelection::from(mode);
            filter_units(
                service,
                UnitFilterBlueprint {
                    visibility: UnitVisibility::from((
                        PlaceholderVisibility::Visibility,
                        VariantVisibility::Concealment,
                    )),
                    ..UnitFilterBlueprint::from((Race::Neutral, modes))
                },
            )
        }

        pub(super) fn filter_kind(
            service: &Units,
            race: Race,
            kind: UnitKind,
        ) -> Vec<&'static str> {
            let modes = ModeSelection::from(UnitMode::Melee);
            filter_units(
                service,
                UnitFilterBlueprint {
                    kind: Some(kind),
                    ..UnitFilterBlueprint::from((race, modes))
                },
            )
        }

        pub(super) fn search_units(
            service: &Units,
            search_field: SearchField,
            search_text: &str,
        ) -> Vec<&'static str> {
            let modes = ModeSelection::default();
            filter_units(
                service,
                UnitFilterBlueprint {
                    search_field,
                    search_text: String::from(search_text),
                    ..UnitFilterBlueprint::from((Race::Human, modes))
                },
            )
        }

        pub(super) fn has_units(units: &[&str], texts: &[&str]) -> bool {
            texts.iter().all(|text| units.contains(text))
        }

        pub(super) fn count_units(units: &[&str], texts: &[&str]) -> usize {
            texts.iter().filter(|text| units.contains(text)).count()
        }
    }

    #[test]
    fn a_structure_with_the_rally_command_alone_is_a_placeholder() {
        let service = fixture::units_factory();
        let units = helper::filter_race_units(&service, Race::Neutral, UnitMode::Campaign);

        let placeholders = helper::filter_placeholders(&service, UnitMode::Campaign);

        assert_eq!(helper::count_units(&units, &RALLY_COMMAND_STRUCTURES), 0);
        assert!(helper::has_units(&placeholders, &RALLY_COMMAND_STRUCTURES));
    }

    #[test]
    fn a_neutral_unit_without_an_ability_is_a_placeholder() {
        let service = fixture::units_factory();
        let units = helper::filter_race_units(&service, Race::Neutral, UnitMode::Melee);

        let placeholders = helper::filter_placeholders(&service, UnitMode::Melee);

        assert_eq!(helper::count_units(&units, &["nanc", "nanw"]), 0);
        assert!(helper::has_units(&placeholders, &["nanc", "nanw"]));
        assert!(helper::has_units(&placeholders, &units));
    }

    #[test]
    fn the_neutral_melee_units_have_the_burrow_units_and_no_unit_of_the_campaign() {
        let service = fixture::units_factory();
        let units = helper::filter_race_units(&service, Race::Neutral, UnitMode::Melee);

        let campaign_units = ["nmyr", "nnsw", "ndrl", "nbel"];

        assert!(helper::has_units(&units, &["nbnb", "nanm"]));
        assert_eq!(helper::count_units(&units, &campaign_units), 0);
    }

    #[test]
    fn no_race_lists_a_unit_of_the_campaign_as_a_melee_unit() {
        let catalog = fixture::catalog_factory();
        let units = Units::from(catalog.clone());
        let modes = ModeSelection::from(UnitMode::Melee);

        let mut listings = Race::RACES.into_iter().map(|race| {
            let filter = UnitFilter::from(UnitFilterBlueprint::from((race, modes)));
            units.resolve_query(filter)
        });

        assert!(listings.all(|listing| {
            let mut entries = listing.entries().iter();
            !listing.entries().is_empty()
                && entries.all(|entry| {
                    let unit = catalog.maybe_unit(entry.identity()).unwrap();
                    unit.mode() == UnitMode::Melee
                })
        }));
    }

    #[test]
    fn a_canonical_unit_replaces_its_variants() {
        let service = fixture::units_factory();
        let races = [Race::Human, Race::Orc, Race::Neutral];

        let [human_units, orc_units, neutral_units] = races
            .map(|race| helper::filter_race_units(&service, race, UnitMode::Melee));

        let orc_variants = ["osw1", "osw2", "osp1", "ohun"];
        let neutral_variants = ["Nal2", "Nalm", "Nrob"];
        assert!(helper::has_units(&human_units, &["hbar", "hrtt", "Hpal"]));
        assert_eq!(helper::count_units(&human_units, &["hmtt", "Huth"]), 0);
        assert!(helper::has_units(
            &orc_units,
            &["obar", "osw3", "osp4", "otbk"]
        ));
        assert_eq!(helper::count_units(&orc_units, &orc_variants), 0);
        assert!(helper::has_units(&neutral_units, &["Nalc", "Ntin"]));
        assert_eq!(helper::count_units(&neutral_units, &neutral_variants), 0);
    }

    #[test]
    fn the_visibility_of_the_variants_leaves_a_placeholder_concealed() {
        let service = fixture::units_factory();
        let modes = ModeSelection::from(UnitMode::Melee);
        let visibilities = [
            PlaceholderVisibility::Concealment,
            PlaceholderVisibility::Visibility,
        ];

        let [units, placeholders] = visibilities.map(|placeholder_visibility| {
            helper::filter_units(
                &service,
                UnitFilterBlueprint {
                    visibility: UnitVisibility::from((
                        placeholder_visibility,
                        VariantVisibility::Visibility,
                    )),
                    ..UnitFilterBlueprint::from((Race::Orc, modes))
                },
            )
        });

        let variants = ["osw1", "osw2", "osw3", "otbk"];
        assert!(helper::has_units(&units, &variants));
        assert_eq!(helper::count_units(&units, &["ohun"]), 0);
        assert!(helper::has_units(&placeholders, &["ohun"]));
    }

    #[test]
    fn a_search_for_a_name_lists_the_canonical_and_the_sold_unit() {
        let service = fixture::units_factory();
        let units = helper::search_units(&service, SearchField::UnitName, "osp1");

        let sold_units = helper::search_units(&service, SearchField::UnitName, "Ogre Mauler");

        assert!(helper::has_units(&units, &["osp4"]));
        assert_eq!(helper::count_units(&units, &["osp1"]), 0);
        assert!(helper::has_units(&sold_units, &["nogm"]));
    }

    #[test]
    fn a_search_for_an_ability_lists_the_units_with_that_ability() {
        let service = fixture::units_factory();
        let search_texts = ["Slow", "ACsw"];

        let mut listings = search_texts
            .map(|search_text| helper::search_units(&service, SearchField::Ability, search_text))
            .into_iter();

        assert!(listings.all(|units| {
            helper::has_units(&units, &["nkog", "nmsn", "nsns"])
                && helper::count_units(&units, &["hfoo"]) == 0
        }));
    }

    #[test]
    fn a_search_for_a_name_ignores_the_abilities() {
        let service = fixture::units_factory();
        let units = helper::search_units(&service, SearchField::UnitName, "Slow");

        let counterpart_units = helper::search_units(&service, SearchField::UnitName, "Footman");

        assert_eq!(helper::count_units(&units, &["nkog"]), 0);
        assert!(helper::has_units(&counterpart_units, &["hfoo"]));
    }

    #[test]
    fn the_soldiers_follow_their_level() {
        let service = fixture::units_factory();
        let units = helper::filter_kind(&service, Race::Human, UnitKind::Soldier);

        let soldiers = ["hfoo", "hrif", "hkni"];

        let soldier_units = units.into_iter().filter(|unit| soldiers.contains(unit));
        assert!(soldier_units.eq(soldiers));
    }

    #[test]
    fn the_upgrades_of_a_structure_are_adjacent() {
        let service = fixture::units_factory();
        let mut chains = [
            (Race::Human, ["htow", "hkee", "hcas"]),
            (Race::Orc, ["ogre", "ostr", "ofrt"]),
            (Race::NightElf, ["etol", "etoa", "etoe"]),
            (Race::Undead, ["unpl", "unp1", "unp2"]),
        ]
        .into_iter();

        assert!(chains.all(|(race, chain)| {
            let structures = helper::filter_kind(&service, race, UnitKind::Structure);
            let mut structures = structures.windows(chain.len());
            structures.any(|structures| structures == chain)
        }));
    }
}
