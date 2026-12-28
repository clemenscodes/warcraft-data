use crate::table::row::Row;
use crate::table::row::key::RowKey;
use domain_driven_design_application::layer::{ApplicationLayer, Layer};
use extraction_core_table::row::view;
use std::fmt;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Copy)]
pub struct RowView<'table> {
    view: view::RowView<'table>,
}

impl Layer for RowView<'_> {
    type Layer = ApplicationLayer;
}

impl<'table> RowView<'table> {
    pub fn key(&self) -> RowKey {
        RowKey::from(self.view.key())
    }

    pub fn row(&self) -> Row<'table> {
        Row::from(self.view.row())
    }

    pub fn maybe_cell(&self, column_name: &str) -> Option<&'table str> {
        self.view.maybe_cell(column_name)
    }
}

impl<'table> From<view::RowView<'table>> for RowView<'table> {
    fn from(view: view::RowView<'table>) -> Self {
        Self { view }
    }
}

impl fmt::Display for RowView<'_> {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        fmt::Display::fmt(&self.view, formatter)
    }
}

#[cfg(test)]
mod tests {
    use crate::table::Table;

    #[test]
    fn a_view_yields_the_cells_of_its_row_by_the_names_of_the_columns() {
        let table = Table::from("C;X1;Y1;K\"unitID\"\nC;X1;Y2;K\"hpea\"");

        let row_view = table.view_rows().next().unwrap();

        let cells = ["unitID", "race"].map(|name| row_view.maybe_cell(name));
        assert_eq!(cells, [Some("hpea"), None]);
        assert_eq!(row_view.key(), 2);
        assert_eq!(Some(row_view.row()), table.maybe_row(row_view.key()));
        assert_eq!(row_view.to_string(), "[2]\nunitID = hpea\n\n");
    }
}
