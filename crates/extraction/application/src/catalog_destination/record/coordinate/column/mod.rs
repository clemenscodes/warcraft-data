use domain_driven_design_application::layer::{ApplicationLayer, Layer};
use extraction_core_record::coordinate::column;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Copy, Default)]
pub enum Column {
    #[default]
    LeftEdge,
    LeftCenter,
    RightCenter,
    RightEdge,
}

impl Layer for Column {
    type Layer = ApplicationLayer;
}

impl From<column::Column> for Column {
    fn from(column: column::Column) -> Self {
        match column {
            column::Column::LeftEdge => Self::LeftEdge,
            column::Column::LeftCenter => Self::LeftCenter,
            column::Column::RightCenter => Self::RightCenter,
            column::Column::RightEdge => Self::RightEdge,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_column_of_the_core_has_its_counterpart() {
        let columns = [
            column::Column::LeftEdge,
            column::Column::LeftCenter,
            column::Column::RightCenter,
            column::Column::RightEdge,
        ];

        let counterparts = columns.map(Column::from);

        assert_eq!(
            counterparts,
            [
                Column::LeftEdge,
                Column::LeftCenter,
                Column::RightCenter,
                Column::RightEdge,
            ]
        );
    }
}
