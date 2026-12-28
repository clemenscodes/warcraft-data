use crate::plan::{CascadePlan, PlannedMove, UnresolvedSlot};
use alloc::format;
use alloc::string::String;
use core::fmt;
use domain_driven_design_application::layer::{DomainLayer, Layer};
use domain_driven_design_application::read_model::ReadModel;
use keybind_core_catalog::Catalog;
use keybind_core_command_card::SlotName;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Copy)]
pub struct PlanReport<'plan> {
    catalog: &'plan Catalog,
    plan: &'plan CascadePlan,
}

impl Layer for PlanReport<'_> {
    type Layer = DomainLayer;
}

impl ReadModel for PlanReport<'_> {}

impl PlanReport<'_> {
    fn format_move(&self, planned_move: &PlannedMove) -> String {
        let slot_identity = planned_move.node_identity().slot_identity();
        let grid_role = planned_move.node_identity().grid_role();
        let name = SlotName::from((self.catalog, slot_identity));
        let source = planned_move.source();
        let target = planned_move.target();
        let carriers = planned_move.carriers();
        let reason = planned_move.reason();
        format!(
            "  {name} ({slot_identity})  [{grid_role}]  ({source}) \u{2192} ({target})  \
             {carriers}  \u{2014} {reason}\n"
        )
    }

    fn format_unresolved_slot(&self, unresolved_slot: &UnresolvedSlot) -> String {
        let slot_identity = unresolved_slot.node_identity().slot_identity();
        let grid_role = unresolved_slot.node_identity().grid_role();
        let name = SlotName::from((self.catalog, slot_identity));
        let coordinate = unresolved_slot.coordinate();
        let carriers = unresolved_slot.carriers();
        format!("  {name} ({slot_identity})  [{grid_role}]  stayed at ({coordinate})  {carriers}\n")
    }
}

impl<'plan> From<(&'plan Catalog, &'plan CascadePlan)> for PlanReport<'plan> {
    fn from((catalog, plan): (&'plan Catalog, &'plan CascadePlan)) -> Self {
        Self { catalog, plan }
    }
}

impl fmt::Display for PlanReport<'_> {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        let Self { plan, .. } = self;
        let moves = plan.moves();
        let unresolved_slots = plan.unresolved_slots();
        if moves.is_empty() && unresolved_slots.is_empty() {
            return formatter.write_str("Cascade plan: no moves \u{2014} queue was empty.\n");
        }
        let move_count = moves.len();
        let unresolved_count = unresolved_slots.len();
        let move_heading = if moves.is_empty() { "" } else { "Moves:\n" };
        let move_lines = moves
            .iter()
            .map(|planned_move| self.format_move(planned_move));
        let move_lines = String::from_iter(move_lines);
        let unresolved_heading = if unresolved_slots.is_empty() {
            ""
        } else {
            "\nUnresolved (no valid position found):\n"
        };
        let unresolved_lines = unresolved_slots
            .iter()
            .map(|unresolved_slot| self.format_unresolved_slot(unresolved_slot));
        let unresolved_lines = String::from_iter(unresolved_lines);
        write!(
            formatter,
            "Cascade plan: {move_count} move(s), {unresolved_count} unresolved\n\n\
             {move_heading}{move_lines}{unresolved_heading}{unresolved_lines}"
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::graph::tests::fixture::card_factory;
    use crate::queue::tests::fixture::{full_card_factory, queue_factory};
    use alloc::string::ToString;
    use keybind_core_catalog::tests::fixture::catalog_factory;
    use keybind_core_slot::tests::fixture::ability_factory;

    #[test]
    fn an_empty_plan_reads_as_a_single_line() {
        let catalog = catalog_factory();
        let plan = CascadePlan::default();

        let plan_report = PlanReport::from((&catalog, &plan));

        let expectation = "Cascade plan: no moves \u{2014} queue was empty.\n";
        assert_eq!(plan_report.to_string(), expectation);
    }

    #[test]
    fn a_plan_reads_as_its_moves_and_its_unresolved_slots() {
        let catalog = catalog_factory();
        let slots = ["AHhb", "AHds"].map(|text| (ability_factory(text), "0,0"));
        let slot_identities = ["AHds", "AHhb"].map(ability_factory);
        let cards = [
            card_factory("Hpal", slots),
            full_card_factory("Hpal", "", slot_identities),
        ];
        let plans = cards.map(|card| CascadePlan::from(&queue_factory(&[card])));

        let texts = plans.map(|plan| PlanReport::from((&catalog, &plan)).to_string());

        let expectation = [
            "\
Cascade plan: 1 move(s), 0 unresolved

Moves:
  Divine Shield (AHds)  [main command]  (0,0) \u{2192} (1,0)  [1 carriers: Hpal]  \u{2014} lost fight to AHhb (1 carriers)
",
            "\
Cascade plan: 0 move(s), 1 unresolved


Unresolved (no valid position found):
  Holy Light (AHhb)  [main command]  stayed at (3,2)  [1 carriers: Hpal]
",
        ];
        assert_eq!(texts, expectation);
    }
}
