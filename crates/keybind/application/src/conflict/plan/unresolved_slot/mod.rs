use crate::conflict::graph::Carriers;
use crate::conflict::graph::node::NodeIdentity;
use crate::coordinate::Coordinate;
use domain_driven_design_application::layer::{ApplicationLayer, Layer};
use domain_driven_design_application::read_model::ReadModel;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct UnresolvedSlot {
    node_identity: NodeIdentity,
    coordinate: Coordinate,
    carriers: Carriers,
}

impl Layer for UnresolvedSlot {
    type Layer = ApplicationLayer;
}

impl ReadModel for UnresolvedSlot {}

impl From<&keybind_core_conflict::plan::UnresolvedSlot> for UnresolvedSlot {
    fn from(unresolved_slot: &keybind_core_conflict::plan::UnresolvedSlot) -> Self {
        Self {
            node_identity: NodeIdentity::from(unresolved_slot.node_identity()),
            coordinate: Coordinate::from(unresolved_slot.coordinate()),
            carriers: Carriers::from(unresolved_slot.carriers()),
        }
    }
}

impl UnresolvedSlot {
    pub fn node_identity(&self) -> NodeIdentity {
        self.node_identity
    }

    pub fn coordinate(&self) -> Coordinate {
        self.coordinate
    }

    pub fn carriers(&self) -> &Carriers {
        &self.carriers
    }
}
