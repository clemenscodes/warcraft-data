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
    content: keybind_core_grid::Coordinate,
}

impl Layer for Coordinate {
    type Layer = ApplicationLayer;
}

impl From<keybind_core_grid::Coordinate> for Coordinate {
    fn from(content: keybind_core_grid::Coordinate) -> Self {
        Self { content }
    }
}

impl From<Coordinate> for keybind_core_grid::Coordinate {
    fn from(coordinate: Coordinate) -> Self {
        coordinate.content
    }
}

impl From<(Column, Row)> for Coordinate {
    fn from((column, row): (Column, Row)) -> Self {
        let grid_column = keybind_core_grid::Column::from(column);
        let grid_row = keybind_core_grid::Row::from(row);
        Self {
            content: keybind_core_grid::Coordinate::from((grid_column, grid_row)),
        }
    }
}

impl Coordinate {
    pub fn column(&self) -> Column {
        Column::from(self.content.column())
    }

    pub fn row(&self) -> Row {
        Row::from(self.content.row())
    }
}

impl FromStr for Coordinate {
    type Err = CoordinateError;

    fn from_str(text: &str) -> Result<Self, Self::Err> {
        let coordinate = text.parse::<keybind_core_grid::Coordinate>();
        coordinate.map(Self::from).map_err(CoordinateError::from)
    }
}

impl fmt::Display for Coordinate {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(formatter, "{}", self.content)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_coordinate_is_the_text_of_its_column_and_its_row() {
        let text = "3,1";

        let coordinate: Coordinate = text.parse().unwrap();

        assert_eq!(
            coordinate,
            Coordinate::from((Column::RightEdge, Row::Middle))
        );
        assert_eq!(coordinate.column(), Column::RightEdge);
        assert_eq!(coordinate.row(), Row::Middle);
        assert_eq!(coordinate.to_string(), text);
    }

    #[test]
    fn a_text_without_a_row_is_an_error() {
        let text = "3";

        let error = text.parse::<Coordinate>().unwrap_err();

        let error_text = "no comma separates the column of the coordinate from its row";
        assert_eq!(error.to_string(), error_text);
    }
}
