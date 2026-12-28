mod affected_unit;
mod colliding_slot;
mod position_group;
mod shared_slot;

use crate::catalog::Catalog;
use crate::command_card::CatalogGrids;
use crate::custom_keys::CustomKeys;
pub use affected_unit::AffectedUnit;
pub use colliding_slot::CollidingSlot;
use domain_driven_design_application::layer::{ApplicationLayer, Layer};
use domain_driven_design_application::read_model::ReadModel;
pub use position_group::PositionGroup;
pub use shared_slot::SharedSlot;
use std::fmt;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Default)]
pub struct CrossUnitCollisionReport {
    content: keybind_core_collision::cross_unit_report::CrossUnitCollisionReport,
    position_groups: Vec<PositionGroup>,
}

impl Layer for CrossUnitCollisionReport {
    type Layer = ApplicationLayer;
}

impl ReadModel for CrossUnitCollisionReport {}

impl From<keybind_core_collision::cross_unit_report::CrossUnitCollisionReport>
    for CrossUnitCollisionReport
{
    fn from(content: keybind_core_collision::cross_unit_report::CrossUnitCollisionReport) -> Self {
        let position_groups = content
            .position_groups()
            .iter()
            .map(PositionGroup::from)
            .collect();
        Self {
            content,
            position_groups,
        }
    }
}

impl From<(&Catalog, &CatalogGrids, &CustomKeys)> for CrossUnitCollisionReport {
    fn from((catalog, catalog_grids, custom_keys): (&Catalog, &CatalogGrids, &CustomKeys)) -> Self {
        Self::from(
            keybind_core_collision::cross_unit_report::CrossUnitCollisionReport::from((
                catalog.content(),
                catalog_grids.content(),
                custom_keys.content(),
            )),
        )
    }
}

impl CrossUnitCollisionReport {
    pub fn position_groups(&self) -> &[PositionGroup] {
        &self.position_groups
    }

    pub fn has_collision(&self) -> bool {
        self.content.has_collision()
    }

    pub fn count_affected_units(&self) -> usize {
        self.content.count_affected_units()
    }

    pub(crate) fn content(
        &self,
    ) -> &keybind_core_collision::cross_unit_report::CrossUnitCollisionReport {
        &self.content
    }
}

impl fmt::Display for CrossUnitCollisionReport {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(formatter, "{}", self.content)
    }
}

#[cfg(test)]
pub(crate) mod tests {
    use super::*;
    use crate::command_card::GridRole;
    use crate::identity::ObjectIdentity;

    pub(crate) mod fixture {
        use super::*;
        use crate::game::record::GameRecord;
        use crate::game::record::object::ObjectRecord;
        use crate::game::record::object::definition::DefinitionRecord;
        use crate::game::record::object::definition::ability::AbilityRecord;
        use crate::game::record::object::definition::unit::UnitRecord;

        pub(crate) fn unit_catalog_factory(
            units: &[&'static str],
            abilities: &[&'static str],
        ) -> Catalog {
            let abilities = abilities.iter().copied();
            let ability_identities: Vec<_> = abilities.map(ObjectIdentity::new).collect();
            let unit_records = units.iter().map(|identity| {
                let unit = UnitRecord {
                    abilities: ability_identities.clone(),
                    ..UnitRecord::default()
                };
                let object_identity = ObjectIdentity::new(identity);
                object_record_factory(object_identity, DefinitionRecord::Unit { unit })
            });
            let ability_records = ability_identities.iter().map(|object_identity| {
                let ability = Box::new(AbilityRecord::default());
                object_record_factory(*object_identity, DefinitionRecord::Ability { ability })
            });
            Catalog::from(GameRecord {
                objects: unit_records.chain(ability_records).collect(),
                ..GameRecord::default()
            })
        }

        fn object_record_factory(
            identity: ObjectIdentity,
            definition: DefinitionRecord,
        ) -> ObjectRecord {
            ObjectRecord {
                identity,
                names: vec![format!("Name {identity}")],
                icons: vec![String::from("commandbuttons/btn.blp")],
                definition,
                ..ObjectRecord::default()
            }
        }

        pub(crate) fn cross_unit_report_factory(text: &str) -> CrossUnitCollisionReport {
            let catalog = unit_catalog_factory(&["hfoo", "hkni"], &["Adef", "Abat"]);
            let catalog_grids = CatalogGrids::from(&catalog);
            let custom_keys = CustomKeys::from((&catalog, text));
            CrossUnitCollisionReport::from((&catalog, &catalog_grids, &custom_keys))
        }
    }

    #[test]
    fn a_group_contains_its_shared_slots_and_its_units() {
        let text = "[Adef]\nButtonpos=2,1\n[Abat]\nButtonpos=2,1\n";

        let cross_unit_report = fixture::cross_unit_report_factory(text);

        let position_group = &cross_unit_report.position_groups()[0];
        let shared_slot = &position_group.shared_slots()[0];
        let affected_unit = &position_group.affected_units()[0];
        let colliding_slot = &affected_unit.colliding_slots()[0];
        let units = ["hfoo", "hkni"].map(ObjectIdentity::new);
        assert!(cross_unit_report.has_collision());
        assert_eq!(cross_unit_report.count_affected_units(), 2);
        assert_eq!(position_group.coordinate().to_string(), "2,1");
        assert_eq!(position_group.grid_role(), GridRole::MainCommand);
        assert_eq!(shared_slot.slot_identity().text(), "Abat");
        assert_eq!(shared_slot.unit_identities(), units);
        assert_eq!(affected_unit.unit_name(), "Name hfoo");
        assert_eq!(affected_unit.unit_identity(), units[0]);
        assert_eq!(colliding_slot.slot_identity().text(), "Abat");
        assert_eq!(colliding_slot.slot_name().text(), "Name Abat");
        assert_eq!(colliding_slot.unit_count(), 2);
    }

    #[test]
    fn abilities_at_positions_of_their_own_have_no_collision() {
        let text = "[Adef]\nButtonpos=0,2\n[Abat]\nButtonpos=1,2\n";

        let cross_unit_report = fixture::cross_unit_report_factory(text);

        assert!(!cross_unit_report.has_collision());
        assert_eq!(cross_unit_report, CrossUnitCollisionReport::default());
        assert_eq!(cross_unit_report.to_string(), "No cross-unit collisions.\n");
    }
}
