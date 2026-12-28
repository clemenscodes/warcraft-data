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

impl From<Row> for warcraft_core_grid::Row {
    fn from(row: Row) -> Self {
        match row {
            Row::Top => Self::Top,
            Row::Middle => Self::Middle,
            Row::Bottom => Self::Bottom,
        }
    }
}

impl From<warcraft_core_grid::Row> for Row {
    fn from(row: warcraft_core_grid::Row) -> Self {
        match row {
            warcraft_core_grid::Row::Top => Self::Top,
            warcraft_core_grid::Row::Middle => Self::Middle,
            warcraft_core_grid::Row::Bottom => Self::Bottom,
        }
    }
}

impl From<Row> for u8 {
    fn from(row: Row) -> Self {
        let grid_row = warcraft_core_grid::Row::from(row);
        Self::from(grid_row)
    }
}

impl From<Row> for usize {
    fn from(row: Row) -> Self {
        let grid_row = warcraft_core_grid::Row::from(row);
        Self::from(grid_row)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_row_is_translated_into_its_counterpart_of_the_core() {
        let rows = [Row::Top, Row::Middle, Row::Bottom];

        let counterparts = rows.map(warcraft_core_grid::Row::from);

        let expectation = [
            warcraft_core_grid::Row::Top,
            warcraft_core_grid::Row::Middle,
            warcraft_core_grid::Row::Bottom,
        ];
        assert_eq!(counterparts, expectation);
        assert_eq!(counterparts.map(Row::from), rows);
    }

    #[test]
    fn a_row_has_its_index() {
        let rows = [Row::Top, Row::Bottom];

        let indexes = rows.map(u8::from);

        assert_eq!(indexes, [0, 2]);
        assert_eq!(rows.map(usize::from), [0, 2]);
    }
}
