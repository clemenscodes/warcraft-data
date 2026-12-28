#[cfg(test)]
mod tests {
    use crate::game_template::tests::fixture::game_factory;
    use keybind_application::command_card::{GridRole, ReplacementUnits};
    use keybind_application::identity::ObjectIdentity;
    use keybind_application::slot::SlotIdentity;

    mod helper {
        use super::*;
        use crate::game_template::tests::fixture::Game;

        pub(super) fn list_slots(game: &Game, unit: &'static str) -> Vec<SlotIdentity> {
            let unit_grids = game.catalog_grids.maybe_unit(ObjectIdentity::new(unit));
            let command_card = unit_grids
                .and_then(|unit_grids| unit_grids.maybe_command_card(GridRole::MainCommand));
            command_card.unwrap().slot_identities().collect()
        }

        pub(super) fn select_slots<'text>(
            game: &Game,
            unit: &'static str,
            texts: &[&'text str],
        ) -> Vec<&'text str> {
            let slot_identities = list_slots(game, unit);
            let texts = texts.iter().copied();
            texts
                .filter(|text| slot_identities.iter().any(|slot| slot.text() == *text))
                .collect()
        }
    }

    #[test]
    fn a_shop_displays_every_unit_and_every_item_it_sells() {
        let game = game_factory();
        let units = ["ngsp", "nzep", "ngir"];
        let items = [
            "stwp", "bspd", "dust", "tret", "prvt", "cnob", "stel", "pnvl", "shea", "spro", "pinv",
        ];

        let unit_slots = helper::select_slots(&game, "ngad", &units);
        let item_slots = helper::select_slots(&game, "ngme", &items);

        assert_eq!(unit_slots, units);
        assert_eq!(item_slots, items);
    }

    #[test]
    fn a_command_card_contains_the_abilities_the_game_displays() {
        let game = game_factory();

        let undead_slots = helper::select_slots(&game, "ugar", &["Aatp"]);
        let human_slots = helper::select_slots(&game, "hphx", &["Apxf", "Ahpe"]);
        let structure_slots = helper::select_slots(&game, "egol", &["Aenc", "Adri"]);
        let upgrade_slots = ["unp1", "unp2"]
            .map(|unit| helper::select_slots(&game, unit, &["Rupm"]));

        assert_eq!(undead_slots, ["Aatp"]);
        assert_eq!(human_slots, ["Ahpe"]);
        assert_eq!(structure_slots, ["Adri"]);
        assert_eq!(upgrade_slots, [["Rupm"], ["Rupm"]]);
    }

    #[test]
    fn a_priest_has_the_abilities_of_the_competitive_game_alone() {
        let game = game_factory();
        let abilities = ["ACd2", "ACdm", "ACf2", "ACfu"];

        let unit_slots = helper::select_slots(&game, "nfsh", &abilities[..2]);
        let counterpart_slots = helper::select_slots(&game, "nith", &abilities);

        assert_eq!(unit_slots, ["ACd2"]);
        assert_eq!(counterpart_slots, ["ACd2", "ACf2"]);
    }

    #[test]
    fn a_hall_displays_the_two_states_of_the_militia_and_a_peasant_a_single_one() {
        let game = game_factory();

        let structure_slots = ["htow", "hkee", "hcas"].map(|unit| helper::list_slots(&game, unit));
        let unit_slots = helper::list_slots(&game, "hpea");

        let slot_counts = structure_slots
            .map(|slots| slots.iter().filter(|slot| slot.text() == "Amic").count());
        let militia_slots: Vec<_> = unit_slots
            .iter()
            .filter(|slot| slot.text() == "Amil")
            .collect();
        assert_eq!(slot_counts, [2, 2, 2]);
        assert!(matches!(militia_slots[..], [SlotIdentity::Ability { .. }]));
    }

    #[test]
    fn a_barracks_displays_the_unit_an_upgrade_replaces_and_never_its_replacement() {
        let game = game_factory();
        let structure = ObjectIdentity::new("obar");

        let texts = helper::select_slots(&game, "obar", &["ocat", "otbk"]);
        let replacement_units = ReplacementUnits::from((&game.catalog, structure));

        let units = ["ohun", "ogru"]
            .map(|unit| replacement_units.maybe_replacement_unit(ObjectIdentity::new(unit)));
        assert_eq!(texts, ["ocat"]);
        assert_eq!(units, [Some(ObjectIdentity::new("otbk")), None]);
    }
}
