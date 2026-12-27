mod listing;

#[cfg(test)]
mod tests {
    use crate::CatalogSource;
    use domain_driven_design_core::entity::Entity;
    use warcraft_application::catalog_source::CatalogSource as _;
    use warcraft_core_ability::{AbilityClass, AbilityDefinition, MAXIMUM_ABILITY_LEVEL};
    use warcraft_core_catalog::Catalog;
    use warcraft_core_grid::{Column, Coordinate, Row};
    use warcraft_core_identity::ObjectIdentity;
    use warcraft_core_item::ItemClass;
    use warcraft_core_object::{Object, ObjectKind};
    use warcraft_core_quantity::Cooldown;
    use warcraft_core_race::Race;
    use warcraft_core_unit::{EditorPresence, UnitDefinition, UnitKind, UnitSpecialty};

    mod fixture {
        use super::*;

        pub(super) fn catalog_factory() -> Catalog {
            CatalogSource::from(()).try_read_catalog().unwrap()
        }

        pub(super) fn unit_factory(catalog: &Catalog, text: &'static str) -> UnitDefinition {
            let unit = catalog.maybe_unit(ObjectIdentity::new(text));
            unit.cloned().unwrap()
        }

        pub(super) fn abilities_factory() -> Vec<AbilityDefinition> {
            let catalog = catalog_factory();
            let objects = catalog.objects().iter();
            let abilities = objects.filter_map(|object| object.definition().maybe_ability());
            abilities.cloned().collect()
        }
    }

    mod helper {
        use super::*;

        pub(super) fn count_identity(identities: &[ObjectIdentity], text: &str) -> usize {
            let identities = identities.iter();
            let identities = identities
                .filter(|identity| identity.text().eq_ignore_ascii_case(text));
            identities.count()
        }

        pub(super) fn has_identities(
            identities: &[ObjectIdentity],
            texts: &[&'static str],
        ) -> bool {
            let mut texts = texts.iter();
            texts.all(|text| identities.contains(&ObjectIdentity::new(text)))
        }

        pub(super) fn count_kind(catalog: &Catalog, race: Race, kind: UnitKind) -> usize {
            let objects = catalog.objects().iter();
            let race_objects = objects.filter(|object| object.maybe_race() == Some(race));
            let units = race_objects.filter_map(|object| object.definition().maybe_unit());
            units.filter(|unit| unit.kind() == kind).count()
        }
    }

    #[test]
    fn the_catalog_has_exactly_the_objects_of_the_game() {
        let catalog = fixture::catalog_factory();

        let object_count = catalog.objects().len();

        assert_eq!(object_count, 1886);
    }

    #[test]
    fn every_object_has_names_and_icons_with_the_extension_of_a_picture() {
        let catalog = fixture::catalog_factory();

        let objects = catalog.objects();

        let mut names = objects.iter().flat_map(Object::names);
        let mut icons = objects.iter().flat_map(Object::icons);
        assert!(objects.iter().all(|object| !object.names().is_empty()));
        assert!(names.all(|name| !name.trim().is_empty()));
        assert!(icons.all(|icon| icon.ends_with(".blp")));
    }

    #[test]
    fn every_identity_is_ascii_and_has_three_or_four_characters_without_a_command() {
        let catalog = fixture::catalog_factory();

        let objects = catalog.objects();

        assert!(objects.iter().all(|object| {
            let text = object.identity().text();
            let character_count = text.chars().count();
            let is_command = object.kind() == ObjectKind::Command;
            text.is_ascii() && (is_command || (3..=4).contains(&character_count))
        }));
    }

    #[test]
    fn the_objects_every_version_of_the_game_has_are_present() {
        let catalog = fixture::catalog_factory();

        let mut identities = [
            "hpea", "htow", "Hamg", "Hpal", "opeo", "ogre", "Opgh", "uaco", "unpl", "Udea", "etol",
            "Emoo", "AHbh", "AHav",
        ]
        .iter()
        .map(|text| catalog.maybe_identity(text));

        assert!(identities.all(|identity| identity.is_some()));
    }

    #[test]
    fn every_ability_has_a_level_with_a_cooldown_below_ten_minutes() {
        let abilities = fixture::abilities_factory();

        let mut cooldowns = abilities.iter().flat_map(AbilityDefinition::cooldowns);
        assert!(cooldowns.all(|cooldown| cooldown <= Cooldown::from(600000)));
        assert!(abilities.iter().all(|ability| {
            let maximum_level = ability.maximum_level();
            let mut levels = 1..=maximum_level;
            (1..=MAXIMUM_ABILITY_LEVEL).contains(&maximum_level)
                && levels.all(|level| ability.try_resolve_cooldown(level).is_ok())
        }));
    }

    #[test]
    fn an_ultimate_ability_has_one_level() {
        let abilities = fixture::abilities_factory();

        let mut ultimate_abilities = abilities
            .iter()
            .filter(|ability| ability.class() == AbilityClass::Ultimate);

        assert!(ultimate_abilities.all(|ability| ability.maximum_level() == 1));
    }

    #[test]
    fn every_unit_has_a_construction_time_below_a_thousand_seconds() {
        let catalog = fixture::catalog_factory();

        let objects = catalog.objects().iter();

        let mut units = objects.filter_map(|object| object.definition().maybe_unit());
        assert!(units.all(|unit| unit.construction_time() < 1000));
    }

    #[test]
    fn every_upgrade_has_a_level() {
        let catalog = fixture::catalog_factory();

        let objects = catalog.objects().iter();

        let mut upgrades = objects.filter_map(|object| object.definition().maybe_upgrade());
        assert!(upgrades.all(|upgrade| upgrade.maximum_level() >= 1));
    }

    #[test]
    fn every_race_of_a_player_has_a_worker_a_hero_and_a_structure() {
        let catalog = fixture::catalog_factory();
        let races = [Race::Human, Race::NightElf, Race::Orc, Race::Undead];

        let mut kinds = [UnitKind::Worker, UnitKind::Hero, UnitKind::Structure].into_iter();

        assert!(kinds.all(|kind| {
            let mut races = races.iter();
            races.all(|race| helper::count_kind(&catalog, *race, kind) > 0)
        }));
    }

    #[test]
    fn the_permanent_the_charged_and_the_power_up_class_have_an_item() {
        let catalog = fixture::catalog_factory();
        let objects = catalog.objects().iter();
        let items = objects.filter_map(|object| object.definition().maybe_item());

        let classes: Vec<ItemClass> = items.map(|item| item.class()).collect();

        assert!(classes.contains(&ItemClass::PermanentItem));
        assert!(classes.contains(&ItemClass::ChargedItem));
        assert!(classes.contains(&ItemClass::PowerUp));
    }

    #[test]
    fn a_unit_has_the_abilities_of_every_balance_variant_once() {
        let catalog = fixture::catalog_factory();
        let unit_abilities = [
            ("nane", "ACvs"),
            ("nane", "ACss"),
            ("ndqp", "ACss"),
            ("ndqp", "ACdr"),
            ("nbnb", "Abu5"),
            ("nanm", "Abu5"),
        ];

        let ability_counts = unit_abilities.map(|(unit, ability)| {
            let unit = fixture::unit_factory(&catalog, unit);
            helper::count_identity(unit.abilities(), ability)
        });

        assert_eq!(ability_counts, [1; 6]);
    }

    #[test]
    fn an_ability_of_a_balance_variant_has_its_default_button_position() {
        let catalog = fixture::catalog_factory();

        let ability = catalog.maybe_ability(ObjectIdentity::new("ACss")).unwrap();

        let position = Coordinate::from((Column::RightCenter, Row::Bottom));
        assert_eq!(ability.maybe_default_button_position(), Some(position));
    }

    #[test]
    fn a_structure_has_every_research_and_every_trained_unit_of_the_base_game() {
        let catalog = fixture::catalog_factory();
        let [human_structure, orc_structure] = ["htow", "obar"]
            .map(|text| fixture::unit_factory(&catalog, text));

        let researches = human_structure.researches();

        let orc_researches = ["Robs", "Rotr", "Robk", "Robf"];
        let orc_units = ["ogru", "ohun", "otbk", "ocat"];
        assert!(helper::has_identities(researches, &["Rhpm", "hkee"]));
        assert!(helper::has_identities(
            human_structure.trained_units(),
            &["hpea"]
        ));
        assert!(helper::has_identities(
            orc_structure.researches(),
            &orc_researches
        ));
        assert!(helper::has_identities(
            orc_structure.trained_units(),
            &orc_units
        ));
    }

    #[test]
    fn a_shop_sells_the_items_of_the_base_game_and_none_of_a_balance_variant() {
        let catalog = fixture::catalog_factory();
        let structure = fixture::unit_factory(&catalog, "ngme");

        let sold_items = structure.sold_items();

        let base_items = [
            "stwp", "bspd", "dust", "tret", "prvt", "cnob", "stel", "pnvl", "shea", "spro", "pinv",
        ];
        let mut variant_items = ["phea", "pman", "wneg", "gemt"].into_iter();
        assert!(helper::has_identities(sold_items, &base_items));
        assert!(variant_items.all(|item| !helper::has_identities(sold_items, &[item])));
        assert_eq!(sold_items.len(), 11);
    }

    #[test]
    fn a_unit_of_a_morph_has_every_ability_of_the_base_game() {
        let catalog = fixture::catalog_factory();
        let unit = fixture::unit_factory(&catalog, "ubsp");

        let abilities = unit.abilities();

        let base_abilities = ["Advm", "Afak", "Aave", "Aabs", "ACmi"];
        assert!(helper::has_identities(abilities, &base_abilities));
    }

    #[test]
    fn a_special_unit_of_the_editor_has_both_of_its_states() {
        let catalog = fixture::catalog_factory();
        let unit = fixture::unit_factory(&catalog, "nowl");

        let editor_presence = unit.editor_presence();

        assert_eq!(editor_presence, EditorPresence::Presence);
        assert_eq!(unit.specialty(), UnitSpecialty::Specialty);
    }
}
