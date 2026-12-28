pub mod column;
pub mod row;

use column::Columns;
use domain_driven_design_application::layer::{ApplicationLayer, Layer};
use row::Row;
use row::key::RowKey;
use row::view::RowView;
use std::fmt;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Default)]
pub struct Table {
    content: extraction_core_table::Table,
}

impl Layer for Table {
    type Layer = ApplicationLayer;
}

impl Table {
    pub fn columns(&self) -> Columns<'_> {
        Columns::from(self.content.columns())
    }

    pub fn maybe_row(&self, row_key: RowKey) -> Option<Row<'_>> {
        let key = extraction_core_table::row::key::RowKey::from(row_key);
        self.content.maybe_row(key).map(Row::from)
    }

    pub fn maybe_cell(&self, row_key: RowKey, column_name: &str) -> Option<&str> {
        let key = extraction_core_table::row::key::RowKey::from(row_key);
        self.content.maybe_cell(key, column_name)
    }

    pub fn view_rows(&self) -> impl Iterator<Item = RowView<'_>> {
        self.content.view_rows().map(RowView::from)
    }
}

impl From<&str> for Table {
    fn from(text: &str) -> Self {
        let content = extraction_core_table::Table::from(text);
        Self { content }
    }
}

impl From<String> for Table {
    fn from(text: String) -> Self {
        Self::from(text.as_str())
    }
}

impl FromIterator<Table> for Table {
    fn from_iter<Tables: IntoIterator<Item = Table>>(tables: Tables) -> Self {
        let content = tables.into_iter().map(|table| table.content).collect();
        Self { content }
    }
}

impl fmt::Display for Table {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        fmt::Display::fmt(&self.content, formatter)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_table_yields_its_cells_by_their_rows_and_the_names_of_their_columns() {
        let text = "C;X1;Y1;K\"unitID\"\nC;X1;Y2;K\"hpea\"\nC;X1;Y3;K\"hfoo\"";

        let table = Table::from(String::from(text));

        let row_keys = table.view_rows().map(|row_view| row_view.key());
        assert_eq!(Vec::from_iter(row_keys), [2, 3]);
        assert_eq!(table.maybe_cell(RowKey::from(2), "unitID"), Some("hpea"));
        assert_eq!(table.maybe_cell(RowKey::from(4), "unitID"), None);
        assert_eq!(table.maybe_row(RowKey::from(4)), None);
        assert_eq!(
            table.to_string(),
            "[2]\nunitID = hpea\n\n[3]\nunitID = hfoo\n\n"
        );
    }

    #[test]
    fn tables_merge_their_columns_and_rows() {
        let texts = [
            "C;X1;Y1;K\"unitID\"\nC;X1;Y2;K\"hpea\"",
            "C;X2;Y1;K\"name\"\nC;X2;Y3;K\"Footman\"",
        ];

        let table = Table::from_iter(texts.map(Table::from));

        assert_eq!(table.maybe_cell(RowKey::from(2), "unitID"), Some("hpea"));
        assert_eq!(table.maybe_cell(RowKey::from(3), "name"), Some("Footman"));
    }
}
