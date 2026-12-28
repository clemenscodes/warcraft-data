pub mod column;
pub mod row;

use column::Column;
use domain_driven_design_application::layer::{ApplicationLayer, Layer};
use extraction_core_record::coordinate;
use row::Row;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Copy, Default)]
pub struct Coordinate {
    pub column: Column,
    pub row: Row,
}

impl Layer for Coordinate {
    type Layer = ApplicationLayer;
}

impl From<coordinate::Coordinate> for Coordinate {
    fn from(coordinate: coordinate::Coordinate) -> Self {
        Self {
            column: Column::from(coordinate.column()),
            row: Row::from(coordinate.row()),
        }
    }
}
