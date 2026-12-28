mod planned_move;
mod reason;
mod report;
mod unresolved_slot;

use domain_driven_design_application::layer::{ApplicationLayer, Layer};
use domain_driven_design_application::read_model::ReadModel;
pub use planned_move::PlannedMove;
pub use reason::MoveReason;
pub use report::PlanReport;
pub use unresolved_slot::UnresolvedSlot;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Default)]
pub struct CascadePlan {
    content: keybind_core_conflict::plan::CascadePlan,
    moves: Vec<PlannedMove>,
    unresolved_slots: Vec<UnresolvedSlot>,
}

impl Layer for CascadePlan {
    type Layer = ApplicationLayer;
}

impl ReadModel for CascadePlan {}

impl From<keybind_core_conflict::plan::CascadePlan> for CascadePlan {
    fn from(content: keybind_core_conflict::plan::CascadePlan) -> Self {
        let moves = content.moves().iter().map(PlannedMove::from).collect();
        let unresolved_slots = content.unresolved_slots().iter();
        let unresolved_slots = unresolved_slots.map(UnresolvedSlot::from).collect();
        Self {
            content,
            moves,
            unresolved_slots,
        }
    }
}

impl CascadePlan {
    pub fn moves(&self) -> &[PlannedMove] {
        &self.moves
    }

    pub fn unresolved_slots(&self) -> &[UnresolvedSlot] {
        &self.unresolved_slots
    }

    pub(crate) fn content(&self) -> &keybind_core_conflict::plan::CascadePlan {
        &self.content
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::catalog::Catalog;
    use crate::collision::cross_unit_report::tests::fixture::unit_catalog_factory;
    use crate::command_card::CatalogGrids;
    use crate::conflict::graph::tests::fixture::conflict_graph_factory;
    use crate::custom_keys::CustomKeys;
    use crate::modification::resolution::ConflictResolution;

    mod fixture {
        use super::*;

        pub(super) fn cascade_plan_factory(catalog: &Catalog, abilities: &[&str]) -> CascadePlan {
            let sections = abilities.iter();
            let sections = sections.map(|ability| format!("[{ability}]\nButtonpos=0,0\n"));
            let text: String = sections.collect();
            let catalog_grids = CatalogGrids::from(catalog);
            let custom_keys = CustomKeys::from((catalog, text.as_str()));
            let resolution = ConflictResolution::from((catalog, &catalog_grids, custom_keys));
            resolution.plan().clone()
        }
    }

    #[test]
    fn a_move_names_the_anchor_that_won_its_cell() {
        let abilities = &["Abat", "Adef"];
        let catalog = unit_catalog_factory(&["hfoo"], abilities);

        let cascade_plan = fixture::cascade_plan_factory(&catalog, abilities);

        let planned_move = &cascade_plan.moves()[0];
        let plan_report = PlanReport::from((&catalog, &cascade_plan));
        let node_identity = planned_move.node_identity();
        assert_eq!(node_identity.slot_identity().text(), "Adef");
        assert_eq!(planned_move.source().to_string(), "0,0");
        assert_eq!(planned_move.target().to_string(), "1,0");
        assert_eq!(planned_move.carriers().count(), 1);
        assert!(matches!(planned_move.reason(), MoveReason::Fight { .. }));
        assert!(cascade_plan.unresolved_slots().is_empty());
        assert!(plan_report.to_string().contains("lost fight to"));
    }

    #[test]
    fn a_plan_names_the_cell_and_the_carriers_of_a_slot_that_remains_in_a_conflict() {
        let text = "[Adef]\nButtonpos=3,2\n[Abat]\nButtonpos=3,2\n";
        let conflict_graph = conflict_graph_factory(text);
        let node_identity = conflict_graph.node(1).node_identity();
        let core_graph = keybind_core_conflict::graph::ConflictGraph::from(conflict_graph);
        let core_node = core_graph.node(1);
        let core_slot = keybind_core_conflict::plan::UnresolvedSlot::from((
            core_node,
            core_node.coordinate(),
        ));
        let core_plan = keybind_core_conflict::plan::CascadePlan::from((
            Vec::new(),
            vec![core_slot],
        ));

        let cascade_plan = CascadePlan::from(core_plan);

        let unresolved_slot = &cascade_plan.unresolved_slots()[0];
        assert_eq!(unresolved_slot.node_identity(), node_identity);
        assert_eq!(unresolved_slot.coordinate().to_string(), "3,2");
        assert_eq!(unresolved_slot.carriers().count(), 2);
        assert!(cascade_plan.moves().is_empty());
    }
}
