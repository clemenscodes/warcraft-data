use alloc::vec::Vec;
use domain_driven_design_application::layer::{DomainLayer, Layer};
use domain_driven_design_application::value_object::ValueObject;
use keybind_core_grid::Coordinate;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub(crate) struct SpillTarget {
    coordinate: Coordinate,
    incumbent_indexes: Vec<usize>,
}

impl Layer for SpillTarget {
    type Layer = DomainLayer;
}

impl ValueObject for SpillTarget {}

impl SpillTarget {
    pub(crate) fn coordinate(&self) -> Coordinate {
        self.coordinate
    }

    pub(crate) fn incumbent_indexes(&self) -> &[usize] {
        &self.incumbent_indexes
    }
}

impl From<(Coordinate, Vec<usize>)> for SpillTarget {
    fn from((coordinate, incumbent_indexes): (Coordinate, Vec<usize>)) -> Self {
        Self {
            coordinate,
            incumbent_indexes,
        }
    }
}
