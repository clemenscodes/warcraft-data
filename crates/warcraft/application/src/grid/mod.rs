mod column;
mod error;
mod row;

pub use column::Column;
use domain_driven_design_application::layer::{ApplicationLayer, Layer};
pub use error::CoordinateError;
pub use row::Row;
use std::fmt;
use std::str::FromStr;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Copy, Default)]
pub struct Coordinate {
    column: Column,
    row: Row,
}

impl Layer for Coordinate {
    type Layer = ApplicationLayer;
}

impl Coordinate {
    pub fn column(&self) -> Column {
        self.column
    }

    pub fn row(&self) -> Row {
        self.row
    }
}

impl From<(Column, Row)> for Coordinate {
    fn from((column, row): (Column, Row)) -> Self {
        Self { column, row }
    }
}

impl From<Coordinate> for warcraft_core_grid::Coordinate {
    fn from(coordinate: Coordinate) -> Self {
        let Coordinate { column, row } = coordinate;
        let grid_column = warcraft_core_grid::Column::from(column);
        let grid_row = warcraft_core_grid::Row::from(row);
        Self::from((grid_column, grid_row))
    }
}

impl From<warcraft_core_grid::Coordinate> for Coordinate {
    fn from(coordinate: warcraft_core_grid::Coordinate) -> Self {
        let column = Column::from(coordinate.column());
        let row = Row::from(coordinate.row());
        Self { column, row }
    }
}

impl FromStr for Coordinate {
    type Err = CoordinateError;

    fn from_str(text: &str) -> Result<Self, Self::Err> {
        warcraft_core_grid::Coordinate::from_str(text)
            .map(Self::from)
            .map_err(CoordinateError::from)
    }
}

impl fmt::Display for Coordinate {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        let coordinate = warcraft_core_grid::Coordinate::from(*self);
        fmt::Display::fmt(&coordinate, formatter)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_coordinate_is_parsed_from_the_text_it_reads_as() {
        let coordinate = Coordinate::from((Column::RightCenter, Row::Middle));

        let text = coordinate.to_string();

        assert_eq!(text, "2,1");
        assert_eq!(text.parse(), Ok(coordinate));
        assert_eq!(coordinate.column(), Column::RightCenter);
        assert_eq!(coordinate.row(), Row::Middle);
    }

    #[test]
    fn a_text_without_a_comma_is_an_error() {
        let text = "2";

        let error = Coordinate::from_str(text).unwrap_err();

        let expectation = "no comma separates the column of the coordinate from its row";
        assert_eq!(error.to_string(), expectation);
    }
}
