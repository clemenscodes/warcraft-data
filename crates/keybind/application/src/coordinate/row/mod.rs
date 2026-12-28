use domain_driven_design_application::layer::{ApplicationLayer, Layer};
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

impl From<keybind_core_grid::Row> for Row {
    fn from(row: keybind_core_grid::Row) -> Self {
        match row {
            keybind_core_grid::Row::Top => Self::Top,
            keybind_core_grid::Row::Middle => Self::Middle,
            keybind_core_grid::Row::Bottom => Self::Bottom,
        }
    }
}

impl From<Row> for keybind_core_grid::Row {
    fn from(row: Row) -> Self {
        match row {
            Row::Top => Self::Top,
            Row::Middle => Self::Middle,
            Row::Bottom => Self::Bottom,
        }
    }
}

impl From<Row> for u8 {
    fn from(row: Row) -> Self {
        let grid_row = keybind_core_grid::Row::from(row);
        Self::from(grid_row)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_row_survives_the_core_and_has_its_index_from_the_top() {
        let rows = [Row::Top, Row::Middle, Row::Bottom];

        let core_rows = rows.map(keybind_core_grid::Row::from);

        assert_eq!(core_rows.map(Row::from), rows);
        assert_eq!(rows.map(u8::from), [0, 1, 2]);
    }
}
