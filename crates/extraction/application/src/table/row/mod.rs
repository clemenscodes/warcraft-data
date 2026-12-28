pub mod key;
pub mod view;

use crate::table::column::key::ColumnKey;
use domain_driven_design_application::layer::{ApplicationLayer, Layer};
use extraction_core_table::{column, row};

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Copy)]
pub struct Row<'table> {
    content: &'table row::Row,
}

impl Layer for Row<'_> {
    type Layer = ApplicationLayer;
}

impl<'table> Row<'table> {
    pub fn maybe_cell(&self, column_key: ColumnKey) -> Option<&'table str> {
        let key = column::key::ColumnKey::from(column_key);
        self.content.maybe_cell(key)
    }

    pub fn cells(&self) -> impl Iterator<Item = (ColumnKey, &'table str)> {
        let cells = self.content.into_iter();
        cells.map(|(column_key, cell)| (ColumnKey::from(*column_key), cell.as_str()))
    }
}

impl<'table> From<&'table row::Row> for Row<'table> {
    fn from(content: &'table row::Row) -> Self {
        Self { content }
    }
}

#[cfg(test)]
mod tests {
    use crate::table::Table;
    use crate::table::column::key::ColumnKey;
    use crate::table::row::key::RowKey;

    #[test]
    fn a_row_contains_its_cells_in_the_order_of_the_columns() {
        let table = Table::from("C;X2;Y2;K\"Peasant\"\nC;X1;Y2;K\"hpea\"");

        let row = table.maybe_row(RowKey::from(2)).unwrap();

        let expectation = [
            (ColumnKey::from(1), "hpea"),
            (ColumnKey::from(2), "Peasant"),
        ];
        assert_eq!(Vec::from_iter(row.cells()), expectation);
        assert_eq!(row.maybe_cell(ColumnKey::from(1)), Some("hpea"));
        assert_eq!(row.maybe_cell(ColumnKey::from(99)), None);
    }
}
