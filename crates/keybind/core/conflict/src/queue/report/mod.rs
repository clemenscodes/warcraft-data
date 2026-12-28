use crate::queue::AssignmentQueue;
use crate::queue::group::AssignmentGroup;
use alloc::format;
use alloc::string::String;
use core::fmt;
use domain_driven_design_application::layer::{DomainLayer, Layer};
use domain_driven_design_application::read_model::ReadModel;
use keybind_core_catalog::Catalog;
use keybind_core_command_card::SlotName;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Copy)]
pub struct QueueReport<'queue> {
    catalog: &'queue Catalog,
    queue: &'queue AssignmentQueue,
}

impl Layer for QueueReport<'_> {
    type Layer = DomainLayer;
}

impl ReadModel for QueueReport<'_> {}

impl QueueReport<'_> {
    fn format_node(&self, node_index: usize) -> String {
        let node = self.queue.graph().node(node_index);
        let slot_identity = node.slot_identity();
        let name = SlotName::from((self.catalog, slot_identity));
        let carriers = node.carriers();
        format!("{name} ({slot_identity})  {carriers}\n")
    }

    fn format_group(&self, ordinal: usize, group: &AssignmentGroup) -> String {
        let cell = group.cell();
        let coordinate = cell.coordinate();
        let grid_role = cell.grid_role();
        let cause = group.cause();
        let mover_count = group.mover_indexes().len();
        let anchor_line = self.format_node(group.anchor_index());
        let mover_lines = group.mover_indexes().iter().map(|mover_index| {
            let mover_line = self.format_node(*mover_index);
            format!("    MOVE    {mover_line}")
        });
        let mover_lines = String::from_iter(mover_lines);
        format!(
            "[{ordinal}] ({coordinate}) [{grid_role}]  {cause}  \u{2014} {mover_count} mover(s)\n    \
             ANCHOR  {anchor_line}{mover_lines}\n"
        )
    }

    fn format_unresolved_node(&self, node_index: usize) -> String {
        let node = self.queue.graph().node(node_index);
        let slot_identity = node.slot_identity();
        let name = SlotName::from((self.catalog, slot_identity));
        let grid_role = node.grid_role();
        let coordinate = self.queue.coordinate(node_index);
        format!("  {name} ({slot_identity})  [{grid_role}]  stuck at ({coordinate})\n")
    }
}

impl<'queue> From<(&'queue Catalog, &'queue AssignmentQueue)> for QueueReport<'queue> {
    fn from((catalog, queue): (&'queue Catalog, &'queue AssignmentQueue)) -> Self {
        Self { catalog, queue }
    }
}

impl fmt::Display for QueueReport<'_> {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        let Self { queue, .. } = self;
        let group_count = queue.groups().len();
        let unresolved_count = queue.unresolved_indexes().len();
        if group_count == 0 && unresolved_count == 0 {
            return formatter
                .write_str("Assignment queue: empty \u{2014} no collisions or gaps to resolve.\n");
        }
        let mover_count = queue.count_movers();
        let ordinals = 1..;
        let group_texts = ordinals
            .zip(queue.groups())
            .map(|(ordinal, group)| self.format_group(ordinal, group));
        let group_texts = String::from_iter(group_texts);
        let unresolved_nodes = queue.unresolved_indexes().iter();
        let unresolved_lines = unresolved_nodes
            .map(|node_index| self.format_unresolved_node(*node_index));
        let unresolved_lines = String::from_iter(unresolved_lines);
        let unresolved_heading = if unresolved_count == 0 {
            ""
        } else {
            "Unresolved:\n"
        };
        write!(
            formatter,
            "Assignment queue: {group_count} group(s), {mover_count} mover(s) total, \
             {unresolved_count} unresolved\n\n{group_texts}{unresolved_heading}{unresolved_lines}"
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
    fn an_empty_queue_reads_as_a_single_line() {
        let catalog = catalog_factory();
        let queue = queue_factory(&[]);

        let queue_report = QueueReport::from((&catalog, &queue));

        assert_eq!(
            queue_report.to_string(),
            "Assignment queue: empty \u{2014} no collisions or gaps to resolve.\n"
        );
    }

    #[test]
    fn a_queue_reads_as_its_groups() {
        let catalog = catalog_factory();
        let slots = ["AHhb", "AHds"].map(|text| (ability_factory(text), "0,0"));
        let queue = queue_factory(&[card_factory("Hpal", slots)]);

        let queue_report = QueueReport::from((&catalog, &queue));

        let expectation = "\
Assignment queue: 1 group(s), 1 mover(s) total, 0 unresolved

[1] (0,0) [main command]  fight  \u{2014} 1 mover(s)
    ANCHOR  Holy Light (AHhb)  [1 carriers: Hpal]
    MOVE    Divine Shield (AHds)  [1 carriers: Hpal]

";
        assert_eq!(queue_report.to_string(), expectation);
    }

    #[test]
    fn the_unresolved_slots_of_a_queue_are_its_last_lines() {
        let catalog = catalog_factory();
        let slot_identities = ["AHds", "AHhb"].map(ability_factory);
        let queue = queue_factory(&[full_card_factory("Hpal", "", slot_identities)]);

        let queue_report = QueueReport::from((&catalog, &queue));

        let expectation = "\nUnresolved:\n  Holy Light (AHhb)  [main command]  stuck at (3,2)\n";
        assert!(queue_report.to_string().ends_with(expectation));
    }
}
