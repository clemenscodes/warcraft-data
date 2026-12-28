mod identity;

use crate::graph::card::CarrierSlot;
use crate::graph::carriers::Carriers;
use core::cmp::Ordering;
use domain_driven_design_application::layer::{DomainLayer, Layer};
use domain_driven_design_application::value_object::ValueObject;
pub use identity::NodeIdentity;
use keybind_core_command_card::GridRole;
use keybind_core_grid::Coordinate;
use keybind_core_slot::SlotIdentity;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct ConflictNode {
    node_identity: NodeIdentity,
    coordinate: Coordinate,
    carriers: Carriers,
    ability_rank: Option<usize>,
}

impl Layer for ConflictNode {
    type Layer = DomainLayer;
}

impl ValueObject for ConflictNode {}

impl ConflictNode {
    pub fn node_identity(&self) -> NodeIdentity {
        self.node_identity
    }

    pub fn slot_identity(&self) -> SlotIdentity {
        self.node_identity.slot_identity()
    }

    pub fn grid_role(&self) -> GridRole {
        self.node_identity.grid_role()
    }

    pub fn coordinate(&self) -> Coordinate {
        self.coordinate
    }

    pub fn carriers(&self) -> &Carriers {
        &self.carriers
    }

    pub fn maybe_ability_rank(&self) -> Option<usize> {
        self.ability_rank
    }

    pub(crate) fn compare_graph_order(&self, counterpart: &Self) -> Ordering {
        let text = self.slot_identity().text();
        let counterpart_text = counterpart.slot_identity().text();
        self.grid_role()
            .cmp(&counterpart.grid_role())
            .then_with(|| text.cmp(counterpart_text))
    }
}

impl From<(CarrierSlot, &[CarrierSlot])> for ConflictNode {
    fn from((first_slot, carrier_slots): (CarrierSlot, &[CarrierSlot])) -> Self {
        let CarrierSlot {
            node_identity,
            coordinate,
            ..
        } = first_slot;
        let carriers = Carriers::from_iter(carrier_slots.iter().map(|slot| slot.carrier));
        let ability_ranks = carrier_slots.iter().filter_map(|slot| slot.ability_rank);
        let ability_rank = ability_ranks.min();
        Self {
            node_identity,
            coordinate,
            carriers,
            ability_rank,
        }
    }
}
