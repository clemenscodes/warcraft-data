use domain_driven_design_application::layer::{ApplicationLayer, Layer};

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

impl From<Column> for warcraft_core_grid::Column {
    fn from(column: Column) -> Self {
        match column {
            Column::LeftEdge => Self::LeftEdge,
            Column::LeftCenter => Self::LeftCenter,
            Column::RightCenter => Self::RightCenter,
            Column::RightEdge => Self::RightEdge,
        }
    }
}

impl From<warcraft_core_grid::Column> for Column {
    fn from(column: warcraft_core_grid::Column) -> Self {
        match column {
            warcraft_core_grid::Column::LeftEdge => Self::LeftEdge,
            warcraft_core_grid::Column::LeftCenter => Self::LeftCenter,
            warcraft_core_grid::Column::RightCenter => Self::RightCenter,
            warcraft_core_grid::Column::RightEdge => Self::RightEdge,
        }
    }
}

impl From<Column> for u8 {
    fn from(column: Column) -> Self {
        let grid_column = warcraft_core_grid::Column::from(column);
        Self::from(grid_column)
    }
}

impl From<Column> for usize {
    fn from(column: Column) -> Self {
        let grid_column = warcraft_core_grid::Column::from(column);
        Self::from(grid_column)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_column_is_translated_into_its_counterpart_of_the_core() {
        let columns = [
            Column::LeftEdge,
            Column::LeftCenter,
            Column::RightCenter,
            Column::RightEdge,
        ];

        let counterparts = columns.map(warcraft_core_grid::Column::from);

        let expectation = [
            warcraft_core_grid::Column::LeftEdge,
            warcraft_core_grid::Column::LeftCenter,
            warcraft_core_grid::Column::RightCenter,
            warcraft_core_grid::Column::RightEdge,
        ];
        assert_eq!(counterparts, expectation);
        assert_eq!(counterparts.map(Column::from), columns);
    }

    #[test]
    fn a_column_has_its_index() {
        let columns = [Column::LeftEdge, Column::RightEdge];

        let indexes = columns.map(u8::from);

        assert_eq!(indexes, [0, 3]);
        assert_eq!(columns.map(usize::from), [0, 3]);
    }
}
