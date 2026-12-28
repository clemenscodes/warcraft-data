use domain_driven_design_application::layer::{DomainLayer, Layer};
use domain_driven_design_application::value_object::ValueObject;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Copy)]
pub struct NodeCollision {
    first_index: usize,
    second_index: usize,
}

impl Layer for NodeCollision {
    type Layer = DomainLayer;
}

impl ValueObject for NodeCollision {}

impl NodeCollision {
    pub fn first_index(&self) -> usize {
        self.first_index
    }

    pub fn second_index(&self) -> usize {
        self.second_index
    }
}

impl From<(usize, usize)> for NodeCollision {
    fn from((first_index, second_index): (usize, usize)) -> Self {
        Self {
            first_index,
            second_index,
        }
    }
}
