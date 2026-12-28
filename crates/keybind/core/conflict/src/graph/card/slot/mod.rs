use crate::graph::card::CardIdentity;
use crate::graph::node::NodeIdentity;
use domain_driven_design_application::layer::{DomainLayer, Layer};
use domain_driven_design_application::value_object::ValueObject;
use keybind_core_grid::Coordinate;
use keybind_core_identity::ObjectIdentity;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Copy)]
pub struct CarrierSlot {
    pub node_identity: NodeIdentity,
    pub carrier: ObjectIdentity,
    pub coordinate: Coordinate,
    pub ability_rank: Option<usize>,
}

impl Layer for CarrierSlot {
    type Layer = DomainLayer;
}

impl ValueObject for CarrierSlot {}

impl CarrierSlot {
    pub(crate) fn resolve_card_identity(&self) -> CardIdentity {
        let grid_role = self.node_identity.grid_role();
        CardIdentity::from((self.carrier, grid_role))
    }
}
