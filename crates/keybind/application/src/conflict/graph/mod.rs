mod carriers;
mod collision;
pub mod node;

use crate::catalog::Catalog;
use crate::command_card::CatalogGrids;
use crate::custom_keys::CustomKeys;
pub use carriers::Carriers;
pub use collision::NodeCollision;
use domain_driven_design_application::layer::{ApplicationLayer, Layer};
use domain_driven_design_application::read_model::ReadModel;
use node::ConflictNode;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Default)]
pub struct ConflictGraph {
    content: keybind_core_conflict::graph::ConflictGraph,
    nodes: Vec<ConflictNode>,
}

impl Layer for ConflictGraph {
    type Layer = ApplicationLayer;
}

impl ReadModel for ConflictGraph {}

impl From<keybind_core_conflict::graph::ConflictGraph> for ConflictGraph {
    fn from(content: keybind_core_conflict::graph::ConflictGraph) -> Self {
        let nodes = content.nodes().iter().map(ConflictNode::from).collect();
        Self { content, nodes }
    }
}

impl From<ConflictGraph> for keybind_core_conflict::graph::ConflictGraph {
    fn from(conflict_graph: ConflictGraph) -> Self {
        conflict_graph.content
    }
}

impl From<(&Catalog, &CatalogGrids, &CustomKeys)> for ConflictGraph {
    fn from((catalog, grids, custom_keys): (&Catalog, &CatalogGrids, &CustomKeys)) -> Self {
        Self::from(keybind_core_conflict::graph::ConflictGraph::from((
            catalog.content(),
            grids.content(),
            custom_keys.content(),
        )))
    }
}

impl ConflictGraph {
    pub fn nodes(&self) -> &[ConflictNode] {
        &self.nodes
    }

    pub fn node(&self, node_index: usize) -> &ConflictNode {
        &self.nodes[node_index]
    }

    pub fn neighbor_indexes(&self, node_index: usize) -> &[usize] {
        self.content.neighbor_indexes(node_index)
    }

    pub fn count_edges(&self) -> usize {
        self.content.count_edges()
    }

    pub fn select_collisions(&self) -> impl Iterator<Item = NodeCollision> {
        self.content.select_collisions().map(NodeCollision::from)
    }
}

#[cfg(test)]
pub(crate) mod tests {
    use super::*;
    use crate::command_card::GridRole;
    use crate::identity::ObjectIdentity;

    pub(crate) mod fixture {
        use super::*;
        use crate::collision::cross_unit_report::tests::fixture::unit_catalog_factory;

        pub(crate) fn conflict_graph_factory(text: &str) -> ConflictGraph {
            let catalog = unit_catalog_factory(&["hfoo", "hkni"], &["Abat", "Adef"]);
            let catalog_grids = CatalogGrids::from(&catalog);
            let custom_keys = CustomKeys::from((&catalog, text));
            ConflictGraph::from((&catalog, &catalog_grids, &custom_keys))
        }
    }

    #[test]
    fn two_slots_of_a_unit_are_neighbors_and_collide_in_a_shared_cell() {
        let text = "[Adef]\nButtonpos=2,1\n[Abat]\nButtonpos=2,1\n";

        let conflict_graph = fixture::conflict_graph_factory(text);

        let node = conflict_graph.node(0);
        let node_identity = node.node_identity();
        let collisions: Vec<_> = conflict_graph.select_collisions().collect();
        assert_eq!(conflict_graph.nodes().len(), 2);
        assert_eq!(conflict_graph.count_edges(), 1);
        assert_eq!(conflict_graph.neighbor_indexes(0), [1]);
        assert_eq!(collisions.len(), 1);
        assert_eq!(collisions[0].first_index(), 0);
        assert_eq!(collisions[0].second_index(), 1);
        assert_eq!(node_identity.slot_identity(), node.slot_identity());
        assert_eq!(node.slot_identity().text(), "Abat");
        assert_eq!(node.grid_role(), GridRole::MainCommand);
        assert_eq!(node.coordinate().to_string(), "2,1");
        assert_eq!(node.carriers().count(), 2);
        assert_eq!(node.carriers().identities()[1], ObjectIdentity::new("hkni"));
    }
}
