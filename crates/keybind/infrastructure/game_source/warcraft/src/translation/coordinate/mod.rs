use domain_driven_design_application::anti_corruption_layer::AntiCorruptionLayer;
use domain_driven_design_application::layer::{InfrastructureLayer, Layer};
use keybind_application::coordinate::{Column, Coordinate, Row};
use warcraft_application::grid;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Copy)]
pub(crate) struct CoordinateTranslation {
    coordinate: grid::Coordinate,
}

impl Layer for CoordinateTranslation {
    type Layer = InfrastructureLayer;
}

impl AntiCorruptionLayer for CoordinateTranslation {}

impl From<grid::Coordinate> for CoordinateTranslation {
    fn from(coordinate: grid::Coordinate) -> Self {
        Self { coordinate }
    }
}

impl CoordinateTranslation {
    pub(crate) fn translate_position(position: Option<grid::Coordinate>) -> Option<Coordinate> {
        position.map(Self::from).map(Coordinate::from)
    }

    fn translate_column(column: grid::Column) -> Column {
        match column {
            grid::Column::LeftEdge => Column::LeftEdge,
            grid::Column::LeftCenter => Column::LeftCenter,
            grid::Column::RightCenter => Column::RightCenter,
            grid::Column::RightEdge => Column::RightEdge,
        }
    }

    fn translate_row(row: grid::Row) -> Row {
        match row {
            grid::Row::Top => Row::Top,
            grid::Row::Middle => Row::Middle,
            grid::Row::Bottom => Row::Bottom,
        }
    }
}

impl From<CoordinateTranslation> for Coordinate {
    fn from(translation: CoordinateTranslation) -> Self {
        let CoordinateTranslation { coordinate } = translation;
        let column = CoordinateTranslation::translate_column(coordinate.column());
        let row = CoordinateTranslation::translate_row(coordinate.row());
        Self::from((column, row))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_column_has_its_counterpart() {
        let columns = [
            grid::Column::LeftEdge,
            grid::Column::LeftCenter,
            grid::Column::RightCenter,
            grid::Column::RightEdge,
        ];

        let counterparts = columns.map(CoordinateTranslation::translate_column);

        let expectation = [
            Column::LeftEdge,
            Column::LeftCenter,
            Column::RightCenter,
            Column::RightEdge,
        ];
        assert_eq!(counterparts, expectation);
    }

    #[test]
    fn every_row_has_its_counterpart() {
        let rows = [grid::Row::Top, grid::Row::Middle, grid::Row::Bottom];

        let counterparts = rows.map(CoordinateTranslation::translate_row);

        let expectation = [Row::Top, Row::Middle, Row::Bottom];
        assert_eq!(counterparts, expectation);
    }
}
