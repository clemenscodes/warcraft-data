mod affected_unit;
mod cell_context;
mod colliding_slot;
mod island;
mod position_group;
mod shared_slot;

use crate::catalog_names::CatalogNames;
pub use affected_unit::AffectedUnit;
use alloc::collections::{BTreeMap, BTreeSet};
use alloc::vec::Vec;
use cell_context::CellContext;
pub use colliding_slot::CollidingSlot;
use core::fmt;
use domain_driven_design_application::layer::{DomainLayer, Layer};
use domain_driven_design_application::read_model::ReadModel;
use keybind_core_catalog::Catalog;
use keybind_core_command_card::CatalogGrids;
use keybind_core_custom_keys::CustomKeys;
use keybind_core_identity::ObjectIdentity;
use keybind_core_slot::{CardContext, SlotIdentity};
pub use position_group::PositionGroup;
pub use shared_slot::SharedSlot;

type SlotUnits = BTreeMap<SlotIdentity, BTreeSet<ObjectIdentity>>;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Default)]
pub struct CrossUnitCollisionReport {
    position_groups: Vec<PositionGroup>,
}

impl Layer for CrossUnitCollisionReport {
    type Layer = DomainLayer;
}

impl ReadModel for CrossUnitCollisionReport {}

impl From<(&Catalog, &CatalogGrids, &CustomKeys)> for CrossUnitCollisionReport {
    fn from((catalog, catalog_grids, custom_keys): (&Catalog, &CatalogGrids, &CustomKeys)) -> Self {
        let catalog_names = CatalogNames::from(catalog);
        let position_groups = Self::group_slots(catalog_grids, custom_keys)
            .into_iter()
            .filter(|(_, slot_units)| slot_units.len() > 1)
            .flat_map(|(cell_context, slot_units)| {
                PositionGroup::compose_groups(cell_context, &slot_units, catalog_names)
            })
            .collect();
        Self { position_groups }
    }
}

impl CrossUnitCollisionReport {
    pub fn position_groups(&self) -> &[PositionGroup] {
        &self.position_groups
    }

    pub fn has_collision(&self) -> bool {
        !self.position_groups.is_empty()
    }

    pub fn count_affected_units(&self) -> usize {
        self.position_groups
            .iter()
            .flat_map(PositionGroup::affected_units)
            .map(AffectedUnit::unit_identity)
            .collect::<BTreeSet<_>>()
            .len()
    }

    fn group_slots(
        catalog_grids: &CatalogGrids,
        custom_keys: &CustomKeys,
    ) -> BTreeMap<CellContext, SlotUnits> {
        let mut cells: BTreeMap<CellContext, SlotUnits> = BTreeMap::new();
        for unit_grids in catalog_grids.units() {
            for command_grid in unit_grids.command_grids() {
                let grid_role = command_grid.grid_role();
                let card_context = CardContext::from(grid_role);
                for slot_identity in command_grid.slot_identities() {
                    let coordinate = custom_keys.maybe_position(slot_identity, card_context);
                    if let Some(coordinate) = coordinate {
                        let cell_context = CellContext::from((coordinate, grid_role));
                        let slot_units = cells.entry(cell_context).or_default();
                        let units = slot_units.entry(slot_identity).or_default();
                        units.insert(unit_grids.unit_identity());
                    }
                }
            }
        }
        cells
    }
}

impl fmt::Display for CrossUnitCollisionReport {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        if self.position_groups.is_empty() {
            return formatter.write_str("No cross-unit collisions.\n");
        }
        self.position_groups
            .iter()
            .try_for_each(|position_group| write!(formatter, "{position_group}"))
    }
}

#[cfg(test)]
pub(crate) mod tests {
    use super::*;
    use alloc::format;
    use alloc::string::String;
    use alloc::string::ToString;
    use keybind_core_command_card::GridRole;

    pub(crate) mod fixture {
        use crate::catalog_names::tests::fixture::object_factory;
        use crate::cross_unit_report::CrossUnitCollisionReport;
        use alloc::format;
        use alloc::vec;
        use keybind_core_catalog::{Catalog, CatalogBlueprint};
        use keybind_core_command_card::CatalogGrids;
        use keybind_core_custom_keys::CustomKeys;
        use keybind_core_identity::ObjectIdentity;
        use keybind_core_object::{Object, ObjectDefinition};
        use keybind_core_unit::{UnitBlueprint, UnitDefinition};

        pub(crate) fn cross_unit_report_factory(text: &str) -> CrossUnitCollisionReport {
            let catalog = group_catalog_factory();
            let catalog_grids = CatalogGrids::from(&catalog);
            let custom_keys = CustomKeys::from((&catalog, text));
            CrossUnitCollisionReport::from((&catalog, &catalog_grids, &custom_keys))
        }

        fn group_catalog_factory() -> Catalog {
            let objects = vec![
                unit_factory(("hfoo", "Footman"), &["Adef", "Abat"]),
                unit_factory(("hkni", "Knight"), &["Adef", "Abat"]),
                unit_factory(("hrif", "Archer"), &["Adef", "Aone"]),
                unit_factory(("ogru", "Grunt"), &["Aroc", "Asal"]),
                unit_factory(("orai", "Raider"), &["Aroc", "Asal"]),
                unit_factory(("nmrl", "Murloc"), &["Aone", "Atwo"]),
                unit_factory(("hcth", ""), &["Adef", "Abat"]),
                ability_factory("Adef"),
                ability_factory("Abat"),
                ability_factory("Aroc"),
                ability_factory("Asal"),
                ability_factory("Aone"),
                ability_factory("Atwo"),
            ];
            Catalog::from(CatalogBlueprint {
                objects,
                ..CatalogBlueprint::default()
            })
        }

        fn unit_factory(
            (text, unit_name): (&'static str, &str),
            abilities: &[&'static str],
        ) -> Object {
            let unit = UnitDefinition::from(UnitBlueprint {
                abilities: abilities.iter().copied().map(ObjectIdentity::new).collect(),
                ..UnitBlueprint::default()
            });
            object_factory((text, unit_name), ObjectDefinition::from(unit))
        }

        fn ability_factory(text: &'static str) -> Object {
            let ability_name = format!("Ability {text}");
            object_factory((text, &ability_name), ObjectDefinition::default())
        }
    }

    #[test]
    fn abilities_at_positions_of_their_own_have_no_collision() {
        let text = "[Adef]\nButtonpos=0,2\n[Abat]\nButtonpos=1,2\n";

        let cross_unit_report = fixture::cross_unit_report_factory(text);

        assert!(!cross_unit_report.has_collision());
        assert_eq!(cross_unit_report, CrossUnitCollisionReport::default());
        let expectation = "No cross-unit collisions.\n";
        assert_eq!(cross_unit_report.to_string(), expectation);
    }

    #[test]
    fn a_collision_of_one_unit_alone_is_not_in_the_report() {
        let text = "[Atwo]\nButtonpos=0,2\n[Asal]\nButtonpos=0,2\n";

        let cross_unit_report = fixture::cross_unit_report_factory(text);

        assert!(!cross_unit_report.has_collision());
    }

    #[test]
    fn a_group_contains_its_shared_slots_and_its_units() {
        let text = "[Adef]\nButtonpos=2,1\n[Abat]\nButtonpos=2,1\n";

        let cross_unit_report = fixture::cross_unit_report_factory(text);

        assert!(cross_unit_report.has_collision());
        assert_eq!(cross_unit_report.count_affected_units(), 2);
        let position_group = &cross_unit_report.position_groups()[0];
        assert_eq!(position_group.coordinate().to_string(), "2,1");
        assert_eq!(position_group.grid_role(), GridRole::MainCommand);
        let shared_slot = &position_group.shared_slots()[0];
        assert_eq!(shared_slot.slot_identity().text(), "Abat");
        let units = ["hcth", "hfoo", "hkni"].map(ObjectIdentity::new);
        assert_eq!(shared_slot.unit_identities(), units);
        let affected_unit = &position_group.affected_units()[0];
        assert_eq!(affected_unit.unit_name(), "Footman");
        assert_eq!(affected_unit.unit_identity(), units[1]);
        let colliding_slot = &affected_unit.colliding_slots()[0];
        assert_eq!(colliding_slot.slot_name().text(), "Ability Abat");
        assert_eq!(colliding_slot.unit_count(), 3);
    }

    #[test]
    fn a_cell_has_a_group_for_every_island_of_its_units() {
        let sections = ["Adef", "Abat", "Aroc", "Asal", "Aone"]
            .map(|text| format!("[{text}]\nButtonpos=0,2\n"));

        let cross_unit_report = fixture::cross_unit_report_factory(&sections.concat());

        let expectation = "Position (0,2) [main command] \u{2014} 3 unit(s) affected:
  Archer (hrif):  Ability Adef [4 units]  ×  Ability Aone [2 units]
  Footman (hfoo):  Ability Abat [3 units]  ×  Ability Adef [4 units]
  Knight (hkni):  Ability Abat [3 units]  ×  Ability Adef [4 units]
Position (0,2) [main command] \u{2014} 2 unit(s) affected:
  Grunt (ogru):  Ability Aroc [2 units]  ×  Ability Asal [2 units]
  Raider (orai):  Ability Aroc [2 units]  ×  Ability Asal [2 units]
";
        assert_eq!(cross_unit_report.to_string(), expectation);
        assert_eq!(cross_unit_report.count_affected_units(), 5);
    }

    #[test]
    fn a_slot_of_a_single_unit_counts_one_unit() {
        let text = "[Aone]\nButtonpos=0,2\n[Atwo]\nButtonpos=0,2\n";

        let cross_unit_report = fixture::cross_unit_report_factory(text);

        let expectation = "Position (0,2) [main command] \u{2014} 1 unit(s) affected:\n  Murloc (nmrl):  Ability Aone [2 units]  ×  Ability Atwo [1 unit]\n";
        assert_eq!(cross_unit_report.to_string(), expectation);
    }

    #[test]
    fn the_groups_have_the_order_of_their_rows_and_then_of_their_columns() {
        let text = "[Adef]\nButtonpos=0,2\n[Abat]\nButtonpos=0,2\n[Aroc]\nButtonpos=3,1\n[Asal]\nButtonpos=3,1\n";

        let cross_unit_report = fixture::cross_unit_report_factory(text);

        let groups = cross_unit_report.position_groups().iter();
        let coordinates: Vec<String> = groups
            .map(|position_group| position_group.coordinate().to_string())
            .collect();
        assert_eq!(coordinates, ["3,1", "0,2"]);
    }
}
