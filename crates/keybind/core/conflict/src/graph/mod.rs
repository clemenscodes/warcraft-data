pub mod card;
mod carriers;
mod collision;
pub mod node;

use alloc::collections::{BTreeMap, BTreeSet};
use alloc::format;
use alloc::string::String;
use alloc::vec;
use alloc::vec::Vec;
use card::{CardIdentity, CarrierCard, CarrierSlot};
pub use carriers::Carriers;
pub use collision::NodeCollision;
use core::cmp::Reverse;
use core::fmt;
use domain_driven_design_application::layer::{DomainLayer, Layer};
use domain_driven_design_application::value_object::ValueObject;
use keybind_core_catalog::Catalog;
use keybind_core_command_card::CatalogGrids;
use keybind_core_custom_keys::CustomKeys;
use keybind_core_identity::ObjectIdentity;
use keybind_core_slot::CardContext;
use keybind_core_unit::UnitDefinition;
use node::{ConflictNode, NodeIdentity};

const REPORT_NODE_COUNT: usize = 5;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Default)]
pub struct ConflictGraph {
    nodes: Vec<ConflictNode>,
    node_indexes: BTreeMap<NodeIdentity, usize>,
    carrier_cards: Vec<CarrierCard>,
    neighbor_indexes: Vec<Vec<usize>>,
}

impl Layer for ConflictGraph {
    type Layer = DomainLayer;
}

impl ValueObject for ConflictGraph {}

impl ConflictGraph {
    pub fn nodes(&self) -> &[ConflictNode] {
        &self.nodes
    }

    pub fn node(&self, node_index: usize) -> &ConflictNode {
        &self.nodes[node_index]
    }

    pub fn maybe_node_index(&self, node_identity: NodeIdentity) -> Option<usize> {
        self.node_indexes.get(&node_identity).copied()
    }

    pub fn carrier_cards(&self) -> &[CarrierCard] {
        &self.carrier_cards
    }

    pub fn neighbor_indexes(&self, node_index: usize) -> &[usize] {
        &self.neighbor_indexes[node_index]
    }

    pub fn count_edges(&self) -> usize {
        let neighbor_count: usize = self.neighbor_indexes.iter().map(Vec::len).sum();
        neighbor_count / 2
    }

    pub fn select_collisions(&self) -> impl Iterator<Item = NodeCollision> {
        let edges = self.neighbor_indexes.iter().enumerate().flat_map(
            |(first_index, neighbors)| {
                neighbors
                    .iter()
                    .map(move |second_index| NodeCollision::from((first_index, *second_index)))
            },
        );
        edges.filter(|edge| {
            let first_node = self.node(edge.first_index());
            let second_node = self.node(edge.second_index());
            edge.first_index() < edge.second_index()
                && first_node.coordinate() == second_node.coordinate()
        })
    }

    fn compute_neighbors(node_count: usize, carrier_cards: &[CarrierCard]) -> Vec<Vec<usize>> {
        let mut neighbor_indexes = vec![Vec::new(); node_count];
        for carrier_card in carrier_cards {
            for node_index in carrier_card.node_indexes() {
                let card_indexes = carrier_card.node_indexes().iter().copied();
                let card_neighbors = card_indexes.filter(|card_index| card_index != node_index);
                neighbor_indexes[*node_index].extend(card_neighbors);
            }
        }
        for neighbors in &mut neighbor_indexes {
            neighbors.sort_unstable();
            neighbors.dedup();
        }
        neighbor_indexes
    }

    fn format_nodes(&self, node_indexes: &[usize]) -> String {
        let report_indexes = node_indexes.iter().take(REPORT_NODE_COUNT);
        let lines = report_indexes.map(|node_index| {
            let node = self.node(*node_index);
            let text = node.slot_identity().text();
            let label = node.grid_role().label();
            let coordinate = node.coordinate();
            let carrier_count = node.carriers().count();
            let degree = self.neighbor_indexes(*node_index).len();
            format!(
                "  {text:12} [{label:12}]  ({coordinate})  {carrier_count} carriers  degree {degree}\n"
            )
        });
        String::from_iter(lines)
    }
}

impl FromIterator<CarrierSlot> for ConflictGraph {
    fn from_iter<CarrierSlots: IntoIterator<Item = CarrierSlot>>(
        carrier_slots: CarrierSlots,
    ) -> Self {
        let mut carrier_slots = Vec::from_iter(carrier_slots);
        carrier_slots.sort_by_key(|carrier_slot| carrier_slot.node_identity);
        let node_slots = carrier_slots.chunk_by(|carrier_slot, next_slot| {
            carrier_slot.node_identity == next_slot.node_identity
        });
        let mut nodes = Vec::from_iter(
            node_slots.map(|node_slots| ConflictNode::from((node_slots[0], node_slots))),
        );
        nodes.sort_by(ConflictNode::compare_graph_order);
        let node_indexes = BTreeMap::from_iter(
            nodes
                .iter()
                .enumerate()
                .map(|(node_index, node)| (node.node_identity(), node_index)),
        );
        let mut card_indexes: BTreeMap<CardIdentity, BTreeSet<usize>> = BTreeMap::new();
        for carrier_slot in &carrier_slots {
            let node_index = node_indexes[&carrier_slot.node_identity];
            let card_identity = carrier_slot.resolve_card_identity();
            card_indexes
                .entry(card_identity)
                .or_default()
                .insert(node_index);
        }
        let carrier_cards = Vec::from_iter(card_indexes.into_iter().map(
            |(card_identity, node_indexes)| {
                let node_indexes = Vec::from_iter(node_indexes);
                CarrierCard::from((card_identity, node_indexes))
            },
        ));
        let neighbor_indexes = Self::compute_neighbors(nodes.len(), &carrier_cards);
        Self {
            nodes,
            node_indexes,
            carrier_cards,
            neighbor_indexes,
        }
    }
}

impl From<(&Catalog, &CatalogGrids, &CustomKeys)> for ConflictGraph {
    fn from((catalog, grids, custom_keys): (&Catalog, &CatalogGrids, &CustomKeys)) -> Self {
        let mut carrier_slots = Vec::new();
        for unit_grids in grids.units() {
            let carrier = unit_grids.unit_identity();
            let abilities = catalog
                .maybe_unit(carrier)
                .map_or(<&[ObjectIdentity]>::default(), UnitDefinition::abilities);
            for command_grid in unit_grids.command_grids() {
                let grid_role = command_grid.grid_role();
                let card_context = CardContext::from(grid_role);
                let positions = command_grid.slot_identities().filter_map(|slot_identity| {
                    let coordinate = custom_keys.maybe_position(slot_identity, card_context)?;
                    let object_identity = slot_identity.object_identity();
                    let ability_rank = abilities
                        .iter()
                        .position(|ability_identity| *ability_identity == object_identity);
                    let node_identity = NodeIdentity::from((slot_identity, grid_role));
                    Some(CarrierSlot {
                        node_identity,
                        carrier,
                        coordinate,
                        ability_rank,
                    })
                });
                carrier_slots.extend(positions);
            }
        }
        Self::from_iter(carrier_slots)
    }
}

impl fmt::Display for ConflictGraph {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        let node_count = self.nodes.len();
        let edge_count = self.count_edges();
        let collision_count = self.select_collisions().count();
        let mut carrier_order = Vec::from_iter(0..node_count);
        carrier_order.sort_by_key(|node_index| Reverse(self.node(*node_index).carriers().count()));
        let mut degree_order = Vec::from_iter(0..node_count);
        degree_order.sort_by_key(|node_index| Reverse(self.neighbor_indexes(*node_index).len()));
        let carrier_lines = self.format_nodes(&carrier_order);
        let degree_lines = self.format_nodes(&degree_order);
        write!(
            formatter,
            "Conflict graph:\n  \
             Nodes:           {node_count}\n  \
             Edges:           {edge_count}\n  \
             Colliding pairs: {collision_count}\n\n\
             Top nodes by carrier count (anchor candidates):\n{carrier_lines}\n\
             Top nodes by conflict degree (hardest to move):\n{degree_lines}"
        )
    }
}

#[cfg(test)]
pub(crate) mod tests {
    use super::*;
    use alloc::string::ToString;
    use fixture::card_factory;
    use keybind_core_catalog::tests::fixture::catalog_factory;
    use keybind_core_command_card::GridRole;
    use keybind_core_identity::ObjectIdentity;
    use keybind_core_slot::tests::fixture::{ability_factory, command_factory, off_state_factory};

    pub(crate) mod fixture {
        use crate::graph::card::CarrierSlot;
        use crate::graph::node::NodeIdentity;
        use alloc::vec::Vec;
        use keybind_core_command_card::GridRole;
        use keybind_core_identity::ObjectIdentity;
        use keybind_core_slot::SlotIdentity;

        pub(crate) fn card_factory<const COUNT: usize>(
            carrier: &'static str,
            slots: [(SlotIdentity, &str); COUNT],
        ) -> Vec<CarrierSlot> {
            let ordinals = 0..;
            let carrier_slots = ordinals.zip(slots).map(|(ordinal, (slot_identity, text))| {
                CarrierSlot {
                    node_identity: NodeIdentity::from((slot_identity, GridRole::MainCommand)),
                    carrier: ObjectIdentity::new(carrier),
                    coordinate: text.parse().unwrap(),
                    ability_rank: Some(ordinal),
                }
            });
            carrier_slots.collect()
        }
    }

    #[test]
    fn the_slots_of_a_card_are_neighbors() {
        let card = card_factory(
            "Hpal",
            [
                (ability_factory("AHhb"), "0,2"),
                (ability_factory("AHds"), "1,2"),
                (command_factory("CmdStop"), "1,0"),
            ],
        );

        let graph = ConflictGraph::from_iter(card);

        let texts = Vec::from_iter(graph.nodes().iter().map(|node| node.slot_identity().text()));
        assert_eq!(texts, ["AHds", "AHhb", "CmdStop"]);
        assert_eq!(graph.count_edges(), 3);
        assert_eq!(graph.neighbor_indexes(1), [0, 2]);
        assert_eq!(graph.node(2).coordinate(), "1,0".parse().unwrap());
    }

    #[test]
    fn a_slot_in_two_cells_of_a_card_is_a_single_node_without_an_edge_to_itself() {
        let ability = ability_factory("AHhb");
        let card = card_factory("Hpal", [(ability, "0,2"), (ability, "0,2")]);

        let graph = ConflictGraph::from_iter(card);

        assert_eq!(graph.nodes().len(), 1);
        assert_eq!(graph.count_edges(), 0);
        assert_eq!(graph.node(0).carriers().count(), 1);
    }

    #[test]
    fn slots_of_two_carriers_are_no_neighbors() {
        let cards = [
            card_factory("Hpal", [(ability_factory("AHhb"), "0,2")]),
            card_factory("Hamg", [(ability_factory("AHbz"), "0,2")]),
        ];

        let graph = ConflictGraph::from_iter(cards.concat());

        assert_eq!(graph.count_edges(), 0);
        assert_eq!(graph.select_collisions().count(), 0);
    }

    #[test]
    fn slots_of_two_grids_are_no_neighbors() {
        let ability = ability_factory("AHhb");
        let research_identity = NodeIdentity::from((ability, GridRole::HeroSkillTree));
        let main_card = card_factory("Hpal", [(ability, "0,2")]);
        let research_menu = main_card.iter().map(|carrier_slot| CarrierSlot {
            node_identity: research_identity,
            ..*carrier_slot
        });
        let carrier_slots = Vec::from_iter(research_menu.chain(main_card.iter().copied()));

        let graph = ConflictGraph::from_iter(carrier_slots);

        assert_eq!(graph.nodes().len(), 2);
        assert_eq!(graph.count_edges(), 0);
        assert_eq!(graph.maybe_node_index(research_identity), Some(1));
        assert_eq!(graph.node(0).grid_role(), GridRole::MainCommand);
    }

    #[test]
    fn two_cases_of_an_identity_are_a_single_node_with_the_carriers_of_both() {
        let cards = [
            card_factory("nmpg", [(ability_factory("Acvs"), "0,2")]),
            card_factory("nssp", [(ability_factory("ACvs"), "0,2")]),
        ];
        let node_identities = ["ACvs", "Acvs", "acvs"]
            .map(|text| NodeIdentity::from((ability_factory(text), GridRole::MainCommand)));

        let graph = ConflictGraph::from_iter(cards.concat());

        let node_indexes = node_identities
            .map(|node_identity| graph.maybe_node_index(node_identity));
        assert_eq!(node_indexes, [Some(0); 3]);
        assert_eq!(graph.node(0).slot_identity().text(), "Acvs");
        assert_eq!(
            graph.node(0).carriers().identities(),
            ["nmpg", "nssp"].map(ObjectIdentity::new)
        );
    }

    #[test]
    fn the_order_of_the_nodes_respects_the_case_and_has_an_ability_before_its_off_state() {
        let card = card_factory(
            "hpea",
            [
                (ability_factory("Ahar"), "0,0"),
                (off_state_factory("AZaa"), "1,0"),
                (ability_factory("AZaa"), "2,0"),
            ],
        );

        let graph = ConflictGraph::from_iter(card);

        let slot_identities = graph.nodes().iter().map(ConflictNode::slot_identity);
        let expectation = [
            ability_factory("AZaa"),
            off_state_factory("AZaa"),
            ability_factory("Ahar"),
        ];
        assert_eq!(Vec::from_iter(slot_identities), expectation);
    }

    #[test]
    fn the_rank_of_an_ability_is_its_best_rank_among_the_carriers() {
        let ability = ability_factory("AHhb");
        let cards = [
            card_factory("Hpal", [(ability_factory("AHds"), "1,2"), (ability, "0,2")]),
            card_factory("Hamg", [(ability, "0,2")]),
        ];

        let graph = ConflictGraph::from_iter(cards.concat());

        let node_identity = NodeIdentity::from((ability, GridRole::MainCommand));
        let node_index = graph.maybe_node_index(node_identity).unwrap();
        assert_eq!(graph.node(node_index).maybe_ability_rank(), Some(0));
    }

    #[test]
    fn neighbors_at_the_same_coordinate_collide() {
        let card = card_factory(
            "Hpal",
            [
                (ability_factory("AHad"), "0,0"),
                (ability_factory("AHds"), "1,0"),
                (ability_factory("AHhb"), "0,0"),
            ],
        );

        let graph = ConflictGraph::from_iter(card);

        let node_collisions = Vec::from_iter(graph.select_collisions());
        assert_eq!(node_collisions, [NodeCollision::from((0, 2))]);
        assert_eq!(node_collisions[0].first_index(), 0);
        assert_eq!(node_collisions[0].second_index(), 2);
    }

    #[test]
    fn a_graph_reads_as_its_counts_and_its_top_nodes() {
        let command = command_factory("CmdPatrol");
        let cards = [
            card_factory(
                "Hpal",
                [
                    (ability_factory("AHad"), "0,0"),
                    (ability_factory("AHds"), "0,0"),
                    (command, "2,0"),
                ],
            ),
            card_factory("hfoo", [(command, "2,0")]),
        ];
        let graph = ConflictGraph::from_iter(cards.concat());

        let text = graph.to_string();

        let expectation = "\
Conflict graph:
  Nodes:           3
  Edges:           3
  Colliding pairs: 1

Top nodes by carrier count (anchor candidates):
  CmdPatrol    [main command]  (2,0)  2 carriers  degree 2
  AHad         [main command]  (0,0)  1 carriers  degree 2
  AHds         [main command]  (0,0)  1 carriers  degree 2

Top nodes by conflict degree (hardest to move):
  AHad         [main command]  (0,0)  1 carriers  degree 2
  AHds         [main command]  (0,0)  1 carriers  degree 2
  CmdPatrol    [main command]  (2,0)  2 carriers  degree 2
";
        assert_eq!(text, expectation);
    }

    #[test]
    fn a_file_yields_the_graph_of_every_unit_with_the_research_positions_of_a_hero() {
        let catalog = catalog_factory();
        let grids = CatalogGrids::from(&catalog);
        let text = "\
[AHds]
Buttonpos=1,2
Researchbuttonpos=1,0

[AHhb]
Buttonpos=0,2
";
        let custom_keys = CustomKeys::from((&catalog, text));

        let graph = ConflictGraph::from((&catalog, &grids, &custom_keys));

        let node_texts = graph.nodes().iter().map(|node| {
            let slot_identity = node.slot_identity();
            let grid_role = node.grid_role();
            let coordinate = node.coordinate();
            let carriers = node.carriers();
            format!("{slot_identity} [{grid_role}] {coordinate} {carriers}")
        });
        let expectation = [
            "AHds [main command] 1,2 [2 carriers: Hpal, Huth]",
            "AHhb [main command] 0,2 [2 carriers: Hpal, Huth]",
            "AHds [research] 1,0 [2 carriers: Hpal, Huth]",
        ];
        assert_eq!(Vec::from_iter(node_texts), expectation);
        assert_eq!(graph.count_edges(), 1);
    }

    #[test]
    fn the_rank_of_an_ability_is_its_index_in_the_list_of_its_unit() {
        let catalog = catalog_factory();
        let grids = CatalogGrids::from(&catalog);
        let custom_keys = CustomKeys::from((
            &catalog,
            "[Ahar]\nButtonpos=3,1\n[Ahrp]\nButtonpos=1,1\n",
        ));

        let graph = ConflictGraph::from((&catalog, &grids, &custom_keys));

        let ranks = graph.nodes().iter().map(ConflictNode::maybe_ability_rank);
        assert_eq!(Vec::from_iter(ranks), [Some(0), Some(2)]);
    }
}
