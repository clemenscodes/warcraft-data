mod phase;

use domain_driven_design_application::layer::{DomainLayer, Layer};
use domain_driven_design_application::value_object::ValueObject;
use keybind_core_catalog::Catalog;
use keybind_core_command_card::CatalogGrids;
use keybind_core_conflict::plan::CascadePlan;
use keybind_core_conflict::queue::QueueScope;
use keybind_core_custom_keys::CustomKeys;
use phase::{CascadePhase, relocate_slot};

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Default)]
pub struct ConflictResolution {
    custom_keys: CustomKeys,
    plan: CascadePlan,
}

impl Layer for ConflictResolution {
    type Layer = DomainLayer;
}

impl ValueObject for ConflictResolution {}

impl ConflictResolution {
    pub fn custom_keys(&self) -> &CustomKeys {
        &self.custom_keys
    }

    pub fn plan(&self) -> &CascadePlan {
        &self.plan
    }
}

impl From<(&Catalog, &CatalogGrids, CustomKeys)> for ConflictResolution {
    fn from((catalog, grids, custom_keys): (&Catalog, &CatalogGrids, CustomKeys)) -> Self {
        let phase = CascadePhase::from(custom_keys.clone())
            .settle_scope(catalog, grids, QueueScope::SharedSlots)
            .settle_scope(catalog, grids, QueueScope::AllSlots);
        let plan = CascadePlan::from(phase);
        let custom_keys = plan.moves().iter().fold(custom_keys, relocate_slot);
        Self { custom_keys, plan }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::position::tests::fixture::custom_keys_factory;
    use alloc::string::ToString;
    use helper::move_texts;
    use keybind_core_catalog::tests::fixture::catalog_factory;

    mod helper {
        use alloc::format;
        use alloc::string::String;
        use alloc::vec::Vec;
        use keybind_core_conflict::plan::CascadePlan;

        pub(super) fn move_texts(plan: &CascadePlan) -> Vec<String> {
            let texts = plan.moves().iter().map(|planned_move| {
                let node_identity = planned_move.node_identity();
                let slot_identity = node_identity.slot_identity();
                let grid_role = node_identity.grid_role();
                let source = planned_move.source();
                let target = planned_move.target();
                format!("{slot_identity} [{grid_role}] {source} {target}")
            });
            texts.collect()
        }
    }

    #[test]
    fn a_resolution_moves_the_abilities_of_a_single_cell_apart() {
        let catalog = catalog_factory();
        let grids = CatalogGrids::from(&catalog);
        let text = "\
[AHds]
Hotkey=D
Buttonpos=0,2
Unbuttonpos=0,2
Researchbuttonpos=0,0

[AHhb]
Hotkey=T
Buttonpos=0,2
Researchbuttonpos=0,0

";

        let resolution = ConflictResolution::from((&catalog, &grids, custom_keys_factory(text)));

        let expectation = "\
[AHds]
Hotkey=D
Buttonpos=0,2
Unbuttonpos=0,2
Researchbuttonpos=0,0

[AHhb]
Hotkey=T
Buttonpos=1,2
Researchbuttonpos=1,0

";
        assert_eq!(resolution.custom_keys().to_string(), expectation);
        assert_eq!(
            move_texts(resolution.plan()),
            ["AHhb [main command] 0,2 1,2", "AHhb [research] 0,0 1,0",]
        );
    }

    #[test]
    fn an_off_state_in_the_cell_of_its_ability_moves_with_it() {
        let catalog = catalog_factory();
        let grids = CatalogGrids::from(&catalog);
        let text = "[ACd2]\nButtonpos=1,2\n\n[ACf2]\nButtonpos=1,2\nUnbuttonpos=1,2\n\n";

        let resolution = ConflictResolution::from((&catalog, &grids, custom_keys_factory(text)));

        let expectation = "[ACd2]\nButtonpos=1,2\n\n[ACf2]\nButtonpos=2,2\nUnbuttonpos=2,2\n\n";
        assert_eq!(resolution.custom_keys().to_string(), expectation);
    }

    #[test]
    fn a_resolution_of_resolved_keys_moves_nothing() {
        let catalog = catalog_factory();
        let grids = CatalogGrids::from(&catalog);
        let text = "[AHds]\nButtonpos=0,2\n[AHhb]\nButtonpos=1,2\n";
        let custom_keys = custom_keys_factory(text);

        let resolution = ConflictResolution::from((&catalog, &grids, custom_keys.clone()));

        assert!(resolution.plan().moves().is_empty());
        assert_eq!(resolution.custom_keys(), &custom_keys);
    }
}
