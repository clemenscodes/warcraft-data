use domain_driven_design_application::anti_corruption_layer::AntiCorruptionLayer;
use domain_driven_design_application::layer::{InfrastructureLayer, Layer};
use extraction_application::catalog_destination::record::coordinate;
use extraction_application::catalog_destination::record::coordinate::{column, row};
use warcraft_application::grid::{Column, Coordinate, Row};

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Copy)]
pub(crate) struct CoordinateTranslation {
    coordinate: coordinate::Coordinate,
}

impl Layer for CoordinateTranslation {
    type Layer = InfrastructureLayer;
}

impl AntiCorruptionLayer for CoordinateTranslation {}

impl From<coordinate::Coordinate> for CoordinateTranslation {
    fn from(coordinate: coordinate::Coordinate) -> Self {
        Self { coordinate }
    }
}

impl CoordinateTranslation {
    pub(crate) fn translate_position(
        position: Option<coordinate::Coordinate>,
    ) -> Option<Coordinate> {
        position.map(Self::from).map(Coordinate::from)
    }

    fn translate_column(column: column::Column) -> Column {
        match column {
            column::Column::LeftEdge => Column::LeftEdge,
            column::Column::LeftCenter => Column::LeftCenter,
            column::Column::RightCenter => Column::RightCenter,
            column::Column::RightEdge => Column::RightEdge,
        }
    }

    fn translate_row(row: row::Row) -> Row {
        match row {
            row::Row::Top => Row::Top,
            row::Row::Middle => Row::Middle,
            row::Row::Bottom => Row::Bottom,
        }
    }
}

impl From<CoordinateTranslation> for Coordinate {
    fn from(translation: CoordinateTranslation) -> Self {
        let coordinate::Coordinate { column, row } = translation.coordinate;
        let column = CoordinateTranslation::translate_column(column);
        let row = CoordinateTranslation::translate_row(row);
        Self::from((column, row))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_column_has_its_counterpart() {
        let columns = [
            column::Column::LeftEdge,
            column::Column::LeftCenter,
            column::Column::RightCenter,
            column::Column::RightEdge,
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
        let rows = [row::Row::Top, row::Row::Middle, row::Row::Bottom];

        let counterparts = rows.map(CoordinateTranslation::translate_row);

        let expectation = [Row::Top, Row::Middle, Row::Bottom];
        assert_eq!(counterparts, expectation);
    }
}
