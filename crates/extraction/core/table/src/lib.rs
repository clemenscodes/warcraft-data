#![no_std]

extern crate alloc;

pub mod column;
pub mod row;

mod record;

use alloc::collections::BTreeMap;
use alloc::string::String;
use alloc::vec::Vec;
use column::Columns;
use core::fmt;
use domain_driven_design_application::layer::{DomainLayer, Layer};
use domain_driven_design_application::value_object::ValueObject;
use record::CellRecord;
use row::Row;
use row::key::RowKey;
use row::view::RowView;

const CELL_PREFIX: &str = "C;";
const TABLE_END: &str = "E";
const NAME_ROW_INDEX: usize = 1;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Default)]
pub struct Table {
    columns: Columns,
    rows: BTreeMap<RowKey, Row>,
}

impl Layer for Table {
    type Layer = DomainLayer;
}

impl ValueObject for Table {}

impl Table {
    pub fn columns(&self) -> &Columns {
        &self.columns
    }

    pub fn maybe_row(&self, row_key: RowKey) -> Option<&Row> {
        self.rows.get(&row_key)
    }

    pub fn maybe_cell(&self, row_key: RowKey, column_name: &str) -> Option<&str> {
        let column_key = self.columns.maybe_key(column_name)?;
        let row = self.maybe_row(row_key)?;
        row.maybe_cell(column_key)
    }

    pub fn view_rows(&self) -> impl Iterator<Item = RowView<'_>> {
        let rows = self.rows.iter();
        rows.map(|(row_key, row)| RowView::from((&self.columns, *row_key, row)))
    }
}

impl From<&str> for Table {
    fn from(text: &str) -> Self {
        let lines = text.lines().map(str::trim);
        let table_lines = lines.take_while(|line| *line != TABLE_END);
        let cell_lines = table_lines.filter(|line| line.starts_with(CELL_PREFIX));
        let mut current_column_key = None;
        let mut current_row_key = None;
        let mut names = BTreeMap::new();
        let mut cells = BTreeMap::new();
        for cell_record in cell_lines.map(CellRecord::from) {
            current_column_key = cell_record.maybe_column_key().or(current_column_key);
            current_row_key = cell_record.maybe_row_key().or(current_row_key);
            let cell_key = current_column_key.zip(current_row_key);
            let Some(((column_key, row_key), cell)) = cell_key.zip(cell_record.maybe_cell()) else {
                continue;
            };
            let cell_text = String::from(cell);
            if row_key == NAME_ROW_INDEX {
                names.insert(column_key, cell_text);
            } else {
                let row_cells: &mut BTreeMap<_, _> = cells.entry(row_key).or_default();
                row_cells.insert(column_key, cell_text);
            }
        }
        let columns = Columns::from_iter(names);
        let table_rows = cells
            .into_iter()
            .map(|(row_key, row_cells)| (row_key, Row::from_iter(row_cells)));
        let rows = BTreeMap::from_iter(table_rows);
        Self { columns, rows }
    }
}

impl From<String> for Table {
    fn from(text: String) -> Self {
        Self::from(text.as_str())
    }
}

impl FromIterator<Table> for Table {
    fn from_iter<Tables: IntoIterator<Item = Table>>(tables: Tables) -> Self {
        let mut table_columns = Vec::new();
        let mut rows = BTreeMap::new();
        for table in tables {
            table_columns.push(table.columns);
            rows.extend(table.rows);
        }
        let columns = Columns::from_iter(table_columns);
        Self { columns, rows }
    }
}

impl fmt::Display for Table {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        self.view_rows()
            .try_for_each(|row_view| write!(formatter, "{row_view}"))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use alloc::string::ToString;
    use column::key::ColumnKey;

    const TABLE_TEXT: &str = r#"ID;P
B;Y1;X2
C;X1;Y1;K"unitID"
C;X2;Y1;K"name"
C;X1;Y2;K"hpea"
C;X2;Y2;K"Peasant"
C;X1;Y3;K"hfoo"
C;X2;K"Footman"
E
C;X1;Y4;K"hkni"
"#;

    #[test]
    fn a_text_without_cells_is_an_empty_table() {
        let texts = ["", "ID;P\nB;Y1;X2\nF;P;FG0G\nE\n"];

        let tables = texts.map(Table::from);

        assert_eq!(tables, [Table::default(), Table::default()]);
        assert_eq!(tables[0].columns().into_iter().count(), 0);
        assert_eq!(tables[0].view_rows().count(), 0);
    }

    #[test]
    fn a_table_contains_the_cells_up_to_its_end() {
        let table = Table::from(String::from(TABLE_TEXT));

        let row_keys = table.view_rows().map(|row_view| row_view.key());

        let row_key = RowKey::from(2);
        assert_eq!(Vec::from_iter(row_keys), [2, 3]);
        assert_eq!(table.columns().into_iter().count(), 2);
        assert_eq!(table.maybe_cell(row_key, "unitID"), Some("hpea"));
        assert_eq!(table.maybe_cell(row_key, "name"), Some("Peasant"));
    }

    #[test]
    fn a_cell_of_an_absent_row_or_column_is_absent() {
        let table = Table::from(TABLE_TEXT);
        let row_key = RowKey::from(2);
        let last_row_key = RowKey::from(4);

        let cells = [
            table.maybe_cell(row_key, "race"),
            table.maybe_cell(last_row_key, "name"),
        ];

        assert_eq!(cells, [None, None]);
        assert_eq!(table.maybe_row(last_row_key), None);
    }

    #[test]
    fn a_row_yields_its_cells_by_their_columns() {
        let table = Table::from(TABLE_TEXT);
        let row_key = RowKey::from(2);

        let row = table.maybe_row(row_key).unwrap();

        assert_eq!(row.maybe_cell(ColumnKey::from(1)), Some("hpea"));
    }

    #[test]
    fn a_record_without_a_row_belongs_to_the_row_before_it() {
        let table = Table::from(TABLE_TEXT);
        let row_key = RowKey::from(3);

        let cell = table.maybe_cell(row_key, "name");

        assert_eq!(cell, Some("Footman"));
    }

    #[test]
    fn a_record_without_a_valid_column_belongs_to_the_column_before_it() {
        let text = r#"C;X1;Y1;K"name"
C;X1;Y2;K"Peasant"
C;Y3;K"Footman"
C;Xbad;Y4;K"Knight"
C;Y5
"#;

        let table = Table::from(text);

        let cells = [2, 3, 4, 5].map(|index| table.maybe_cell(RowKey::from(index), "name"));
        let expectation = [Some("Peasant"), Some("Footman"), Some("Knight"), None];
        assert_eq!(cells, expectation);
    }

    #[test]
    fn a_first_record_without_a_valid_cell_key_is_left_out() {
        let text = r#"C;Xabc;Yzzz;K"name""#;

        let table = Table::from(text);

        assert_eq!(table, Table::default());
    }

    #[test]
    fn rows_are_in_the_order_of_their_keys() {
        let text = r#"C;X1;Y1;K"name"
C;X1;Y3;K"Footman"
C;X1;Y2;K"Peasant"
"#;

        let table = Table::from(text);

        let row_keys = table.view_rows().map(|row_view| row_view.key());
        assert_eq!(Vec::from_iter(row_keys), [2, 3]);
    }

    #[test]
    fn tables_merge_their_columns_and_rows() {
        let texts = [
            "C;X1;Y1;K\"unitID\"\nC;X1;Y2;K\"hpea\"\nC;X1;Y4;K\"hkni\"",
            "C;X2;Y1;K\"name\"\nC;X2;Y3;K\"Footman\"\nC;X2;Y4;K\"Knight\"",
        ];

        let table = Table::from_iter(texts.map(Table::from));

        let row_keys = [2, 3, 4].map(RowKey::from);
        let cells = row_keys.map(|row_key| table.maybe_cell(row_key, "unitID"));
        let names = row_keys.map(|row_key| table.maybe_cell(row_key, "name"));
        assert_eq!(cells, [Some("hpea"), None, None]);
        assert_eq!(names, [None, Some("Footman"), Some("Knight")]);
    }

    #[test]
    fn a_table_reads_as_its_rows() {
        let table = Table::from(TABLE_TEXT);

        let output = table.to_string();

        let expectation = r#"[2]
unitID = hpea
name = Peasant

[3]
unitID = hfoo
name = Footman

"#;
        assert_eq!(output, expectation);
    }
}
