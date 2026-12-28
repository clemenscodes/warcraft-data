mod hotkey_collision;
mod position_collision;
mod unit_collisions;

use crate::catalog_names::CatalogNames;
use alloc::vec::Vec;
use core::fmt;
use domain_driven_design_application::layer::{DomainLayer, Layer};
use domain_driven_design_application::read_model::ReadModel;
pub use hotkey_collision::HotkeyCollision;
use keybind_core_catalog::Catalog;
use keybind_core_command_card::CatalogGrids;
use keybind_core_custom_keys::CustomKeys;
use keybind_core_identity::ObjectIdentity;
use keybind_core_layout::GridLayout;
pub use position_collision::PositionCollision;
pub use unit_collisions::UnitCollisions;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Default)]
pub struct UnitCollisionReport {
    units: Vec<UnitCollisions>,
}

impl Layer for UnitCollisionReport {
    type Layer = DomainLayer;
}

impl ReadModel for UnitCollisionReport {}

impl From<(&Catalog, &CatalogGrids, &CustomKeys, &GridLayout)> for UnitCollisionReport {
    fn from(
        (catalog, catalog_grids, custom_keys, grid_layout): (
            &Catalog,
            &CatalogGrids,
            &CustomKeys,
            &GridLayout,
        ),
    ) -> Self {
        let catalog_names = CatalogNames::from(catalog);
        let mut units: Vec<UnitCollisions> = catalog_grids
            .units()
            .iter()
            .filter_map(|unit_grids| {
                let unit_name = catalog_names.maybe_unit_name(unit_grids.unit_identity())?;
                let source = (unit_grids, unit_name, custom_keys, grid_layout);
                Some(UnitCollisions::from(source))
            })
            .filter(UnitCollisions::has_collision)
            .collect();
        units.sort();
        Self { units }
    }
}

impl UnitCollisionReport {
    pub fn units(&self) -> &[UnitCollisions] {
        &self.units
    }

    pub fn has_collision(&self) -> bool {
        !self.units.is_empty()
    }

    pub fn select_unit(&self, unit_identity: ObjectIdentity) -> Self {
        let units = self
            .units
            .iter()
            .filter(|unit_collisions| unit_collisions.unit_identity() == unit_identity)
            .cloned()
            .collect();
        Self { units }
    }
}

impl fmt::Display for UnitCollisionReport {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        if self.units.is_empty() {
            return formatter.write_str("No collisions.\n");
        }
        self.units
            .iter()
            .try_for_each(|unit_collisions| write!(formatter, "{unit_collisions}"))
    }
}

#[cfg(test)]
pub(crate) mod tests {
    use super::*;
    use alloc::format;
    use alloc::string::ToString;
    use alloc::vec;
    use keybind_core_command_card::GridRole;
    use keybind_core_key::letter::Letter;

    pub(crate) mod fixture {
        use crate::catalog_names::tests::fixture::object_factory;
        use crate::unit_report::UnitCollisionReport;
        use alloc::string::String;
        use alloc::vec;
        use keybind_core_ability::{
            AbilityBlueprint, AbilityDefinition, OffState, OffStateBlueprint,
        };
        use keybind_core_catalog::tests::fixture::catalog_factory;
        use keybind_core_catalog::{Catalog, CatalogBlueprint};
        use keybind_core_command_card::CatalogGrids;
        use keybind_core_custom_keys::CustomKeys;
        use keybind_core_grid::{Column, Coordinate, Row};
        use keybind_core_identity::ObjectIdentity;
        use keybind_core_layout::GridLayout;
        use keybind_core_object::{Object, ObjectBlueprint, ObjectDefinition};
        use keybind_core_unit::{UnitBlueprint, UnitDefinition, UnitKind};

        pub(crate) fn unit_report_factory(text: &str) -> UnitCollisionReport {
            let catalog = catalog_factory();
            let catalog_grids = CatalogGrids::from(&catalog);
            let custom_keys = CustomKeys::from((&catalog, text));
            let grid_layout = GridLayout::default();
            UnitCollisionReport::from((&catalog, &catalog_grids, &custom_keys, &grid_layout))
        }

        pub(crate) fn structure_report_factory(text: &str) -> UnitCollisionReport {
            let coordinate = Coordinate::from((Column::LeftEdge, Row::Bottom));
            let off_position = Coordinate::from((Column::RightEdge, Row::Bottom));
            let off_state = OffState::from(OffStateBlueprint {
                button_position: Some(off_position),
                ..OffStateBlueprint::default()
            });
            let ability = AbilityDefinition::from(AbilityBlueprint {
                off_state,
                ..AbilityBlueprint::default()
            });
            let ability_object = Object::from(ObjectBlueprint {
                identity: ObjectIdentity::new("Amor"),
                icons: vec![String::from("commandbuttons/btnmorph.blp")],
                default_button_position: Some(coordinate),
                definition: ObjectDefinition::from(ability),
                ..ObjectBlueprint::default()
            });
            let structure = UnitDefinition::from(UnitBlueprint {
                kind: UnitKind::Structure,
                abilities: vec![ObjectIdentity::new("Amor")],
                ..UnitBlueprint::default()
            });
            let definition = ObjectDefinition::from(structure);
            let catalog = Catalog::from(CatalogBlueprint {
                objects: vec![
                    object_factory(("hbar", "Barracks"), definition),
                    ability_object,
                ],
                ..CatalogBlueprint::default()
            });
            let catalog_grids = CatalogGrids::from(&catalog);
            let custom_keys = CustomKeys::from((&catalog, text));
            let grid_layout = GridLayout::default();
            UnitCollisionReport::from((&catalog, &catalog_grids, &custom_keys, &grid_layout))
        }
    }

    const UNIT_IDENTITY: ObjectIdentity = ObjectIdentity::new("Hpal");
    const POSITION_TEXT: &str = "[AHhb]\nButtonpos=0,2\n[AHds]\nButtonpos=0,2\n";

    #[test]
    fn a_file_without_a_position_has_no_collision() {
        let text = "[AHhb]\nHotkey=Q\n[AHds]\nHotkey=Q\nButtonpos=0,0\n";

        let unit_report = fixture::unit_report_factory(text);

        assert!(!unit_report.has_collision());
        assert_eq!(unit_report, UnitCollisionReport::default());
        assert_eq!(unit_report.to_string(), "No collisions.\n");
    }

    #[test]
    fn abilities_with_a_shared_position_share_the_letter_of_its_cell() {
        let text = POSITION_TEXT;

        let unit_report = fixture::unit_report_factory(text).select_unit(UNIT_IDENTITY);

        let expectation = "Paladin (Hpal):\n  position (0,2) MainCommand  AHhb, AHds\n  hotkey Z MainCommand  AHhb, AHds\n";
        assert!(unit_report.has_collision());
        assert_eq!(unit_report.to_string(), expectation);
        let unit_collisions = &unit_report.units()[0];
        assert_eq!(unit_collisions.unit_name(), "Paladin");
        let position_collision = &unit_collisions.position_collisions()[0];
        assert_eq!(position_collision.grid_role(), GridRole::MainCommand);
        assert_eq!(position_collision.coordinate().to_string(), "0,2");
        assert_eq!(position_collision.slot_identities().len(), 2);
        let hotkey_collision = &unit_collisions.hotkey_collisions()[0];
        assert_eq!(hotkey_collision.grid_role(), GridRole::MainCommand);
        assert_eq!(hotkey_collision.coordinate().to_string(), "0,2");
        assert_eq!(Ok(hotkey_collision.letter()), Letter::try_from('Z'));
        assert_eq!(hotkey_collision.slot_identities().len(), 2);
    }

    #[test]
    fn abilities_with_a_shared_hotkey_collide_at_the_cell_of_its_letter() {
        let text = "[AHhb]\nHotkey=Q\nButtonpos=0,2\n[AHds]\nHotkey=Q,Q,Q\nButtonpos=1,2\n";

        let unit_report = fixture::unit_report_factory(text).select_unit(UNIT_IDENTITY);

        let expectation = "Paladin (Hpal):\n  hotkey Q MainCommand  AHhb, AHds\n";
        assert_eq!(unit_report.to_string(), expectation);
    }

    #[test]
    fn a_hotkey_without_a_cell_in_the_layout_has_no_collision() {
        let texts = ["P", "512", "F5"].map(|hotkey| {
            format!(
                "[AHhb]\nHotkey={hotkey}\nButtonpos=0,2\n[AHds]\nHotkey={hotkey}\nButtonpos=1,2\n"
            )
        });

        let reports = texts.map(|text| fixture::unit_report_factory(&text));

        assert_eq!(reports, [(); 3].map(|()| UnitCollisionReport::default()));
    }

    #[test]
    fn a_hotkey_of_the_skill_tree_collides_in_the_skill_tree_alone() {
        let hero_text = "[AHhb]\nHotkey=Q\nButtonpos=0,2\n[AHds]\nResearchhotkey=Q\nResearchbuttonpos=1,0\n";
        let skill_tree_text = "[AHhb]\nResearchhotkey=Q\nResearchbuttonpos=0,0\n[AHds]\nResearchhotkey=Q\nResearchbuttonpos=1,0\n";

        let reports = [hero_text, skill_tree_text]
            .map(|text| fixture::unit_report_factory(text).select_unit(UNIT_IDENTITY));

        let expectation = "Paladin (Hpal):\n  hotkey Q HeroSkillTree  AHhb, AHds\n";
        let texts = reports.map(|unit_report| unit_report.to_string());
        assert_eq!(texts, ["No collisions.\n", expectation]);
    }

    #[test]
    fn an_off_state_and_a_command_with_a_shared_hotkey_collide() {
        let text = "[Amil]\nUnhotkey=M\nUnbuttonpos=2,2\n[CmdMove]\nHotkey=M\nButtonpos=0,0\n[CmdStop]\nHotkey=E\nButtonpos=1,0\n[CmdAttack]\nHotkey=E\nButtonpos=3,0\n";

        let unit_report = fixture::unit_report_factory(text)
            .select_unit(ObjectIdentity::new("HMIL"));

        let unit_collisions = &unit_report.units()[0];
        let expectation = "  hotkey E MainCommand  CmdStop, CmdAttack\n";
        assert!(unit_collisions.to_string().ends_with(expectation));
        assert_eq!(unit_collisions.position_collisions(), []);
    }

    #[test]
    fn an_ability_and_its_off_state_with_a_shared_letter_do_not_collide_by_hotkey() {
        let text = "[Amor]\nHotkey=Q\nButtonpos=0,2\nUnhotkey=Q\nUnbuttonpos=0,2\n";

        let unit_report = fixture::structure_report_factory(text);

        let expectation = "Barracks (hbar):\n  position (0,2) MainCommand  Amor, Amor\n";
        assert_eq!(unit_report.to_string(), expectation);
    }

    #[test]
    fn the_units_have_the_order_of_their_names() {
        let text = "[CmdMove]\nButtonpos=0,0\n[CmdStop]\nButtonpos=0,0\n";

        let unit_report = fixture::unit_report_factory(text);

        let units = unit_report.units().iter();
        let unit_names: Vec<&str> = units.map(UnitCollisions::unit_name).collect();
        assert!(unit_names.len() > 1);
        assert!(unit_names.windows(2).all(|names| names[0] <= names[1]));
    }

    #[test]
    fn a_report_selects_a_unit_in_every_case() {
        let unit_report = fixture::unit_report_factory(POSITION_TEXT);
        let identities = ["Hpal", "HPAL", "AHhb"].map(ObjectIdentity::new);

        let reports = identities.map(|identity| unit_report.select_unit(identity));

        let unit_identities = reports.each_ref().map(|unit_report| {
            let units = unit_report.units().iter();
            Vec::from_iter(units.map(UnitCollisions::unit_identity))
        });
        assert_eq!(
            unit_identities,
            [vec![UNIT_IDENTITY], vec![UNIT_IDENTITY], vec![]]
        );
        assert_eq!(reports[0], reports[1]);
    }
}
