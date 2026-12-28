use domain_driven_design_application::layer::{ApplicationLayer, Layer};
use domain_driven_design_application::read_model::ReadModel;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Copy)]
pub struct NodeCollision {
    first_index: usize,
    second_index: usize,
}

impl Layer for NodeCollision {
    type Layer = ApplicationLayer;
}

impl ReadModel for NodeCollision {}

impl From<keybind_core_conflict::graph::NodeCollision> for NodeCollision {
    fn from(node_collision: keybind_core_conflict::graph::NodeCollision) -> Self {
        Self {
            first_index: node_collision.first_index(),
            second_index: node_collision.second_index(),
        }
    }
}

impl NodeCollision {
    pub fn first_index(&self) -> usize {
        self.first_index
    }

    pub fn second_index(&self) -> usize {
        self.second_index
    }
}
