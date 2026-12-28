mod build_menu;
mod card_draft;
mod main_card;
mod skill_tree;
mod slot_source;
mod uprooted_form;

use crate::command_grid::CommandGrid;
use crate::grid_role::GridRole;
use alloc::vec;
use alloc::vec::Vec;
use build_menu::BuildMenu;
use domain_driven_design_application::layer::{DomainLayer, Layer};
use domain_driven_design_application::read_model::ReadModel;
use keybind_core_catalog::Catalog;
use keybind_core_identity::ObjectIdentity;
use keybind_core_slot::CommandCard;
use keybind_core_unit::UnitKind;
use main_card::MainCard;
use skill_tree::SkillTree;
use slot_source::SlotSource;
use uprooted_form::UprootedForm;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct UnitGrids {
    unit_identity: ObjectIdentity,
    command_grids: Vec<CommandGrid>,
}

impl Layer for UnitGrids {
    type Layer = DomainLayer;
}

impl ReadModel for UnitGrids {}

impl From<ObjectIdentity> for UnitGrids {
    fn from(unit_identity: ObjectIdentity) -> Self {
        let command_grids = vec![CommandGrid::default()];
        Self {
            unit_identity,
            command_grids,
        }
    }
}

impl From<(&Catalog, ObjectIdentity)> for UnitGrids {
    fn from((catalog, unit_identity): (&Catalog, ObjectIdentity)) -> Self {
        let Some(definition) = catalog.maybe_unit(unit_identity) else {
            return Self::from(unit_identity);
        };
        let slot_source = SlotSource::from((catalog, unit_identity, definition));
        Self::from(slot_source)
    }
}

impl From<SlotSource<'_>> for UnitGrids {
    fn from(slot_source: SlotSource<'_>) -> Self {
        let unit_identity = slot_source.unit_identity();
        let main_card = MainCard::from(slot_source);
        let main_grid = CommandGrid::from((GridRole::MainCommand, CommandCard::from(main_card)));
        let definition = slot_source.definition();
        let submenu = match definition.kind() {
            UnitKind::Hero if !definition.hero_abilities().is_empty() => {
                let skill_tree = SkillTree::from(slot_source);
                Some((GridRole::HeroSkillTree, CommandCard::from(skill_tree)))
            }
            UnitKind::Worker if !definition.structures().is_empty() => {
                let build_menu = BuildMenu::from(slot_source);
                Some((GridRole::BuildMenu, CommandCard::from(build_menu)))
            }
            UnitKind::Structure if slot_source.catalog().has_root_ability(unit_identity) => {
                let uprooted_form = UprootedForm::from(slot_source);
                Some((GridRole::UprootedForm, CommandCard::from(uprooted_form)))
            }
            UnitKind::Hero | UnitKind::Worker | UnitKind::Structure | UnitKind::Soldier => None,
        };
        let subordinate_grid = submenu.map(CommandGrid::from);
        let command_grids = Vec::from_iter([main_grid].into_iter().chain(subordinate_grid));
        Self {
            unit_identity,
            command_grids,
        }
    }
}

impl UnitGrids {
    pub fn unit_identity(&self) -> ObjectIdentity {
        self.unit_identity
    }

    pub fn command_grids(&self) -> &[CommandGrid] {
        &self.command_grids
    }

    pub fn maybe_command_card(&self, grid_role: GridRole) -> Option<&CommandCard> {
        self.command_grids
            .iter()
            .find(|command_grid| command_grid.grid_role() == grid_role)
            .map(CommandGrid::command_card)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::catalog_grids::tests::fixture::{
        ability_factory, coordinate_factory, object_catalog_factory, structure_catalog_factory,
        unit_factory,
    };
    use keybind_core_catalog::tests::fixture::catalog_factory;
    use keybind_core_slot::SlotIdentity;
    use keybind_core_unit::UnitBlueprint;

    mod helper {
        use super::{CommandCard, GridRole, ObjectIdentity, SlotIdentity, UnitGrids};
        use alloc::vec::Vec;

        pub(super) fn slot_texts(unit_grids: &UnitGrids, grid_role: GridRole) -> Vec<&'static str> {
            let slot_identities = unit_grids
                .maybe_command_card(grid_role)
                .into_iter()
                .flat_map(CommandCard::slot_identities);
            slot_identities
                .map(|slot_identity| slot_identity.text())
                .collect()
        }

        pub(super) fn object_slots(
            unit_grids: &UnitGrids,
            text: &'static str,
        ) -> Vec<SlotIdentity> {
            let object_identity = ObjectIdentity::new(text);
            let main_card = unit_grids.maybe_command_card(GridRole::MainCommand);
            main_card
                .into_iter()
                .flat_map(CommandCard::slot_identities)
                .filter(|slot_identity| slot_identity.object_identity() == object_identity)
                .collect()
        }

        pub(super) fn grid_roles(unit_grids: &UnitGrids) -> Vec<GridRole> {
            let command_grids = unit_grids.command_grids().iter();
            command_grids
                .map(|command_grid| command_grid.grid_role())
                .collect()
        }
    }

    #[test]
    fn an_unknown_unit_has_an_empty_main_grid() {
        let catalog = catalog_factory();
        let identities = ["AHhb", "zzzz"].map(ObjectIdentity::new);

        let units = identities.map(|identity| UnitGrids::from((&catalog, identity)));

        let expectation = identities.map(|identity| UnitGrids {
            unit_identity: identity,
            command_grids: vec![CommandGrid::default()],
        });
        assert_eq!(units, expectation);
    }

    #[test]
    fn a_soldier_has_its_main_grid_alone() {
        let catalog = catalog_factory();
        let unit_identity = ObjectIdentity::new("hfoo");

        let unit_grids = UnitGrids::from((&catalog, unit_identity));

        assert_eq!(unit_grids.unit_identity(), unit_identity);
        assert_eq!(helper::grid_roles(&unit_grids), [GridRole::MainCommand]);
        assert!(!helper::slot_texts(&unit_grids, GridRole::MainCommand).is_empty());
        assert_eq!(unit_grids.maybe_command_card(GridRole::BuildMenu), None);
    }

    #[test]
    fn a_worker_has_the_menu_of_its_structures() {
        let catalog = catalog_factory();
        let unit_identity = ObjectIdentity::new("hpea");

        let unit_grids = UnitGrids::from((&catalog, unit_identity));

        let grid_roles = [GridRole::MainCommand, GridRole::BuildMenu];
        assert_eq!(helper::grid_roles(&unit_grids), grid_roles);
        let menu_texts = helper::slot_texts(&unit_grids, GridRole::BuildMenu);
        assert!(menu_texts.contains(&"hbar"));
        assert!(menu_texts.contains(&"CmdCancel"));
        let main_texts = helper::slot_texts(&unit_grids, GridRole::MainCommand);
        assert!(main_texts.contains(&"CmdAttack"));
    }

    #[test]
    fn a_hero_has_the_tree_of_its_skills() {
        let catalog = catalog_factory();
        let unit_identity = ObjectIdentity::new("Hpal");

        let unit_grids = UnitGrids::from((&catalog, unit_identity));

        let grid_roles = [GridRole::MainCommand, GridRole::HeroSkillTree];
        assert_eq!(helper::grid_roles(&unit_grids), grid_roles);
        let main_texts = helper::slot_texts(&unit_grids, GridRole::MainCommand);
        let skill_tree_texts = helper::slot_texts(&unit_grids, GridRole::HeroSkillTree);
        for ability in ["AHhb", "AHds", "AHre", "AHad"] {
            assert!(main_texts.contains(&ability));
            assert!(skill_tree_texts.contains(&ability));
        }
        assert!(main_texts.contains(&"CmdSelectSkill"));
        assert!(skill_tree_texts.contains(&"CmdCancel"));
    }

    #[test]
    fn a_hero_ability_of_a_single_level_has_no_button() {
        let coordinate = Some(coordinate_factory(0, 0));
        let hero = UnitBlueprint {
            kind: UnitKind::Hero,
            hero_abilities: ["Aaml", "AHre"].map(ObjectIdentity::new).to_vec(),
            ..UnitBlueprint::default()
        };
        let catalog = object_catalog_factory(vec![
            unit_factory(("Hleo", None), hero),
            ability_factory(("Aaml", coordinate), None),
        ]);
        let unit_identity = ObjectIdentity::new("Hleo");

        let unit_grids = UnitGrids::from((&catalog, unit_identity));

        assert_eq!(helper::object_slots(&unit_grids, "Aaml"), []);
        assert_eq!(helper::object_slots(&unit_grids, "AHre").len(), 1);
    }

    #[test]
    fn a_structure_without_roots_has_its_main_grid_alone() {
        let catalog = catalog_factory();
        let unit_identity = ObjectIdentity::new("htow");

        let unit_grids = UnitGrids::from((&catalog, unit_identity));

        assert_eq!(helper::grid_roles(&unit_grids), [GridRole::MainCommand]);
    }

    #[test]
    fn an_ancient_has_the_grid_of_its_uprooted_form() {
        let catalog = catalog_factory();
        let unit_identity = ObjectIdentity::new("etol");

        let unit_grids = UnitGrids::from((&catalog, unit_identity));

        let grid_roles = [GridRole::MainCommand, GridRole::UprootedForm];
        assert_eq!(helper::grid_roles(&unit_grids), grid_roles);
        let main_texts = helper::slot_texts(&unit_grids, GridRole::MainCommand);
        let uprooted_form_texts = helper::slot_texts(&unit_grids, GridRole::UprootedForm);
        assert!(main_texts.contains(&"Aent"));
        assert!(!uprooted_form_texts.contains(&"Aent"));
        assert!(uprooted_form_texts.contains(&"CmdMove"));
    }

    #[test]
    fn an_ancient_eats_trees_only_in_its_uprooted_form() {
        let catalog = catalog_factory();
        let unit_identity = ObjectIdentity::new("ncta");

        let unit_grids = UnitGrids::from((&catalog, unit_identity));

        assert_eq!(helper::object_slots(&unit_grids, "Aeat"), []);
        let uprooted_form_texts = helper::slot_texts(&unit_grids, GridRole::UprootedForm);
        assert!(uprooted_form_texts.contains(&"Aeat"));
    }

    #[test]
    fn units_for_sale_with_a_shared_cell_all_have_a_slot() {
        let coordinate = Some(coordinate_factory(0, 0));
        let structure = UnitBlueprint {
            kind: UnitKind::Structure,
            sold_units: ["ngsp", "nzep", "ngir"].map(ObjectIdentity::new).to_vec(),
            ..UnitBlueprint::default()
        };
        let catalog = object_catalog_factory(vec![
            unit_factory(("ngad", None), structure),
            unit_factory(("ngsp", coordinate), UnitBlueprint::default()),
            unit_factory(("nzep", coordinate), UnitBlueprint::default()),
            unit_factory(("ngir", None), UnitBlueprint::default()),
        ]);

        let unit_grids = UnitGrids::from((&catalog, ObjectIdentity::new("ngad")));

        let texts = helper::slot_texts(&unit_grids, GridRole::MainCommand);
        assert_eq!(texts, ["ngsp", "nzep", "ngir"]);
    }

    #[test]
    fn an_item_for_sale_has_a_slot() {
        let catalog = catalog_factory();
        let unit_identity = ObjectIdentity::new("ngme");

        let unit_grids = UnitGrids::from((&catalog, unit_identity));

        assert_eq!(helper::object_slots(&unit_grids, "stwp").len(), 1);
        assert_eq!(helper::object_slots(&unit_grids, "bspd").len(), 1);
    }

    #[test]
    fn a_research_without_a_cell_has_a_slot() {
        let structure = UnitBlueprint {
            kind: UnitKind::Structure,
            researches: vec![ObjectIdentity::new("Rupm")],
            ..UnitBlueprint::default()
        };
        let catalog = object_catalog_factory(vec![
            unit_factory(("unp1", None), structure),
            ability_factory(("Rupm", None), None),
        ]);

        let unit_grids = UnitGrids::from((&catalog, ObjectIdentity::new("unp1")));

        assert_eq!(helper::object_slots(&unit_grids, "Rupm").len(), 1);
    }

    #[test]
    fn a_concealed_ability_has_no_slot_and_the_next_ability_has_one() {
        let coordinate = Some(coordinate_factory(0, 2));
        let catalog = object_catalog_factory(vec![
            ability_factory(("Ahpe", coordinate), None),
            ability_factory(("Adri", coordinate), None),
        ]);
        let units = ["hphx", "egol"].map(ObjectIdentity::new);

        let [soldier, structure] = units.map(|unit| UnitGrids::from((&catalog, unit)));

        assert_eq!(helper::object_slots(&soldier, "Apxf"), []);
        assert_eq!(helper::object_slots(&soldier, "Ahpe").len(), 1);
        assert_eq!(helper::object_slots(&structure, "Aenc"), []);
        assert_eq!(helper::object_slots(&structure, "Adri").len(), 1);
    }

    #[test]
    fn a_structure_shows_an_ability_and_its_off_state_in_two_cells() {
        let coordinate = Some(coordinate_factory(1, 2));
        let off_position = Some(coordinate_factory(2, 2));
        let catalog = object_catalog_factory(vec![ability_factory(
            ("Amic", coordinate),
            off_position,
        )]);
        let structures = ["htow", "hkee", "hcas"].map(ObjectIdentity::new);

        let units = structures.map(|structure| UnitGrids::from((&catalog, structure)));

        for unit_grids in units {
            let slots = helper::object_slots(&unit_grids, "Amic");
            assert!(matches!(
                slots[..],
                [SlotIdentity::Ability { .. }, SlotIdentity::OffState { .. }]
            ));
        }
    }

    #[test]
    fn the_cell_of_a_second_ability_is_no_cell_for_an_off_state() {
        let coordinate = Some(coordinate_factory(1, 2));
        let off_position = Some(coordinate_factory(2, 2));
        let structure = UnitBlueprint {
            kind: UnitKind::Structure,
            abilities: ["Amic", "Argl"].map(ObjectIdentity::new).to_vec(),
            ..UnitBlueprint::default()
        };
        let catalog = object_catalog_factory(vec![
            unit_factory(("htow", None), structure),
            ability_factory(("Amic", coordinate), off_position),
            ability_factory(("Argl", off_position), None),
        ]);

        let unit_grids = UnitGrids::from((&catalog, ObjectIdentity::new("htow")));

        let texts = helper::slot_texts(&unit_grids, GridRole::MainCommand);
        assert_eq!(texts, ["Amic", "Argl"]);
    }

    #[test]
    fn a_peasant_has_a_single_button_for_the_militia() {
        let catalog = catalog_factory();
        let unit_identity = ObjectIdentity::new("hpea");

        let unit_grids = UnitGrids::from((&catalog, unit_identity));

        let slots = helper::object_slots(&unit_grids, "Amil");
        assert!(matches!(slots[..], [SlotIdentity::Ability { .. }]));
    }

    #[test]
    fn the_militia_and_a_burrowed_unit_show_the_off_state_of_their_ability() {
        let catalog = catalog_factory();
        let units = ["hmil", "ucrm"].map(ObjectIdentity::new);

        let [worker, soldier] = units.map(|unit| UnitGrids::from((&catalog, unit)));

        let worker_slots = helper::object_slots(&worker, "Amil");
        assert!(matches!(worker_slots[..], [SlotIdentity::OffState { .. }]));
        let soldier_slots = helper::object_slots(&soldier, "Abur");
        assert!(matches!(soldier_slots[..], [SlotIdentity::OffState { .. }]));
    }

    #[test]
    fn a_barracks_shows_a_unit_and_its_replacement_as_a_single_button() {
        let catalog = structure_catalog_factory();

        let unit_grids = UnitGrids::from((&catalog, ObjectIdentity::new("obar")));

        let texts = helper::slot_texts(&unit_grids, GridRole::MainCommand);
        assert!(texts.contains(&"ogru"));
        assert!(texts.contains(&"ohun"));
        assert!(texts.contains(&"ocat"));
        assert!(!texts.contains(&"otbk"));
    }
}
