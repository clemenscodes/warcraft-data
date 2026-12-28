use domain_driven_design_application::layer::{ApplicationLayer, Layer};
use extraction_core_record::coordinate::row;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Copy, Default)]
pub enum Row {
    #[default]
    Top,
    Middle,
    Bottom,
}

impl Layer for Row {
    type Layer = ApplicationLayer;
}

impl From<row::Row> for Row {
    fn from(row: row::Row) -> Self {
        match row {
            row::Row::Top => Self::Top,
            row::Row::Middle => Self::Middle,
            row::Row::Bottom => Self::Bottom,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_row_of_the_core_has_its_counterpart() {
        let rows = [row::Row::Top, row::Row::Middle, row::Row::Bottom];

        let counterparts = rows.map(Row::from);

        assert_eq!(counterparts, [Row::Top, Row::Middle, Row::Bottom,]);
    }
}
