use crate::graph::Carriers;
use crate::graph::node::{ConflictNode, NodeIdentity};
use domain_driven_design_application::layer::{DomainLayer, Layer};
use domain_driven_design_application::value_object::ValueObject;
use keybind_core_grid::Coordinate;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct UnresolvedSlot {
    node_identity: NodeIdentity,
    coordinate: Coordinate,
    carriers: Carriers,
}

impl Layer for UnresolvedSlot {
    type Layer = DomainLayer;
}

impl ValueObject for UnresolvedSlot {}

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

impl From<(&ConflictNode, Coordinate)> for UnresolvedSlot {
    fn from((node, coordinate): (&ConflictNode, Coordinate)) -> Self {
        Self {
            node_identity: node.node_identity(),
            coordinate,
            carriers: node.carriers().clone(),
        }
    }
}
