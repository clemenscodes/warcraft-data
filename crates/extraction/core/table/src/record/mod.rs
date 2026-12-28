use crate::column::key::ColumnKey;
use crate::row::key::RowKey;
use domain_driven_design_application::layer::{DomainLayer, Layer};
use domain_driven_design_application::value_object::ValueObject;

const COLUMN_PREFIX: char = 'X';
const ROW_PREFIX: char = 'Y';
const CELL_PREFIX: char = 'K';
const QUOTE: char = '"';

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Copy, Default)]
pub(crate) struct CellRecord<'text> {
    column_key: Option<ColumnKey>,
    row_key: Option<RowKey>,
    cell: Option<&'text str>,
}

impl Layer for CellRecord<'_> {
    type Layer = DomainLayer;
}

impl ValueObject for CellRecord<'_> {}

impl<'text> CellRecord<'text> {
    pub(crate) fn maybe_column_key(&self) -> Option<ColumnKey> {
        self.column_key
    }

    pub(crate) fn maybe_row_key(&self) -> Option<RowKey> {
        self.row_key
    }

    pub(crate) fn maybe_cell(&self) -> Option<&'text str> {
        self.cell
    }
}

impl<'text> From<&'text str> for CellRecord<'text> {
    fn from(line: &'text str) -> Self {
        let mut cell_record = Self::default();
        for field in line.split(';') {
            if let Some(index_text) = field.strip_prefix(COLUMN_PREFIX) {
                let index_outcome = index_text.parse::<usize>();
                cell_record.column_key = index_outcome.into_iter().map(ColumnKey::from).next();
            } else if let Some(index_text) = field.strip_prefix(ROW_PREFIX) {
                let index_outcome = index_text.parse::<usize>();
                cell_record.row_key = index_outcome.into_iter().map(RowKey::from).next();
            } else if let Some(cell_text) = field.strip_prefix(CELL_PREFIX) {
                let quoted_text = cell_text
                    .strip_prefix(QUOTE)
                    .and_then(|front_text| front_text.strip_suffix(QUOTE));
                cell_record.cell = Some(quoted_text.unwrap_or(cell_text));
            }
        }
        cell_record
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_record_contains_its_column_its_row_and_its_cell() {
        let line = r#"C;X3;Y7;K"Peasant""#;

        let cell_record = CellRecord::from(line);

        assert_eq!(cell_record.maybe_column_key(), Some(ColumnKey::from(3)));
        assert_eq!(cell_record.maybe_row_key(), Some(RowKey::from(7)));
        assert_eq!(cell_record.maybe_cell(), Some("Peasant"));
    }

    #[test]
    fn a_record_without_valid_fields_is_empty() {
        let lines = ["C", "C;Xabc;Yzzz", "C;X;Y-1", "C;F1"];

        let cell_records = lines.map(CellRecord::from);

        assert_eq!(cell_records, [CellRecord::default(); 4]);
    }

    #[test]
    fn a_cell_loses_the_quotes_around_it_alone() {
        let lines = ["C;K42", r#"C;K"42""#, r#"C;K"42"#, r#"C;K""#, r#"C;K"""#];

        let cells = lines.map(|line| CellRecord::from(line).maybe_cell().unwrap());

        assert_eq!(cells, ["42", "42", r#""42"#, r#"""#, ""]);
    }
}
