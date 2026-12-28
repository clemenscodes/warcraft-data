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

impl From<keybind_core_grid::Column> for Column {
    fn from(column: keybind_core_grid::Column) -> Self {
        match column {
            keybind_core_grid::Column::LeftEdge => Self::LeftEdge,
            keybind_core_grid::Column::LeftCenter => Self::LeftCenter,
            keybind_core_grid::Column::RightCenter => Self::RightCenter,
            keybind_core_grid::Column::RightEdge => Self::RightEdge,
        }
    }
}

impl From<Column> for keybind_core_grid::Column {
    fn from(column: Column) -> Self {
        match column {
            Column::LeftEdge => Self::LeftEdge,
            Column::LeftCenter => Self::LeftCenter,
            Column::RightCenter => Self::RightCenter,
            Column::RightEdge => Self::RightEdge,
        }
    }
}

impl From<Column> for u8 {
    fn from(column: Column) -> Self {
        let grid_column = keybind_core_grid::Column::from(column);
        Self::from(grid_column)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_column_survives_the_core_and_has_its_index_from_the_left() {
        let columns = [
            Column::LeftEdge,
            Column::LeftCenter,
            Column::RightCenter,
            Column::RightEdge,
        ];

        let core_columns = columns.map(keybind_core_grid::Column::from);

        assert_eq!(core_columns.map(Column::from), columns);
        assert_eq!(columns.map(u8::from), [0, 1, 2, 3]);
    }
}
