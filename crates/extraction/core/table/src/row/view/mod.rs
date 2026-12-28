use crate::column::Columns;
use crate::row::Row;
use crate::row::key::RowKey;
use alloc::format;
use core::fmt;
use domain_driven_design_application::layer::{DomainLayer, Layer};
use domain_driven_design_application::value_object::ValueObject;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Copy)]
pub struct RowView<'table> {
    columns: &'table Columns,
    key: RowKey,
    row: &'table Row,
}

impl Layer for RowView<'_> {
    type Layer = DomainLayer;
}

impl ValueObject for RowView<'_> {}

impl<'table> RowView<'table> {
    pub fn key(&self) -> RowKey {
        self.key
    }

    pub fn row(&self) -> &'table Row {
        self.row
    }

    pub fn maybe_cell(&self, column_name: &str) -> Option<&'table str> {
        let column_key = self.columns.maybe_key(column_name)?;
        self.row.maybe_cell(column_key)
    }
}

impl<'table> From<(&'table Columns, RowKey, &'table Row)> for RowView<'table> {
    fn from((columns, key, row): (&'table Columns, RowKey, &'table Row)) -> Self {
        Self { columns, key, row }
    }
}

impl fmt::Display for RowView<'_> {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        let mut text = format!("[{}]\n", self.key);
        for (column_key, cell) in self.row {
            let column_name = self.columns.maybe_name(*column_key).unwrap_or_default();
            if !column_name.is_empty() {
                let line = format!("{column_name} = {cell}\n");
                text.push_str(&line);
            }
        }
        writeln!(formatter, "{text}")
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::column::key::ColumnKey;
    use alloc::string::String;
    use alloc::string::ToString;

    mod fixture {
        use super::*;

        pub(super) fn columns_factory() -> Columns {
            let column_names = [(1, "unitID"), (2, "name"), (3, "")].map(|(index, name)| {
                let column_key = ColumnKey::from(index);
                (column_key, String::from(name))
            });
            Columns::from_iter(column_names)
        }

        pub(super) fn row_factory() -> Row {
            let cells = [(1, "hpea"), (3, "human"), (4, "level")].map(|(index, cell)| {
                let column_key = ColumnKey::from(index);
                (column_key, String::from(cell))
            });
            Row::from_iter(cells)
        }
    }

    #[test]
    fn a_view_yields_the_cells_of_its_row_by_the_names_of_the_columns() {
        let columns = fixture::columns_factory();
        let row = fixture::row_factory();
        let row_key = RowKey::from(2);

        let row_view = RowView::from((&columns, row_key, &row));

        let cells = ["unitID", "name", "race"].map(|name| row_view.maybe_cell(name));
        assert_eq!(cells, [Some("hpea"), None, None]);
        assert_eq!(row_view.key(), row_key);
        assert_eq!(row_view.row(), &row);
    }

    #[test]
    fn a_view_reads_without_the_cells_of_columns_without_a_name() {
        let columns = fixture::columns_factory();
        let row = fixture::row_factory();
        let row_key = RowKey::from(2);
        let row_view = RowView::from((&columns, row_key, &row));

        let output = row_view.to_string();

        assert_eq!(output, "[2]\nunitID = hpea\n\n");
    }
}
