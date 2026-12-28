pub mod key;
pub mod view;

use crate::column::key::ColumnKey;
use alloc::collections::BTreeMap;
use alloc::collections::btree_map;
use alloc::string::String;
use domain_driven_design_application::layer::{DomainLayer, Layer};
use domain_driven_design_application::value_object::ValueObject;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Default)]
pub struct Row {
    cells: BTreeMap<ColumnKey, String>,
}

impl Layer for Row {
    type Layer = DomainLayer;
}

impl ValueObject for Row {}

impl Row {
    pub fn maybe_cell(&self, column_key: ColumnKey) -> Option<&str> {
        self.cells.get(&column_key).map(String::as_str)
    }
}

impl FromIterator<(ColumnKey, String)> for Row {
    fn from_iter<Cells: IntoIterator<Item = (ColumnKey, String)>>(row_cells: Cells) -> Self {
        let cells = BTreeMap::from_iter(row_cells);
        Self { cells }
    }
}

impl<'cell> IntoIterator for &'cell Row {
    type Item = (&'cell ColumnKey, &'cell String);
    type IntoIter = btree_map::Iter<'cell, ColumnKey, String>;

    fn into_iter(self) -> Self::IntoIter {
        self.cells.iter()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use alloc::vec::Vec;

    #[test]
    fn a_row_contains_its_cells_in_the_order_of_the_columns() {
        let row_cells = [(2, "Peasant"), (1, "hpea")].map(|(index, cell)| {
            let column_key = ColumnKey::from(index);
            (column_key, String::from(cell))
        });

        let row = Row::from_iter(row_cells);

        let cells = row.into_iter().map(|(_, cell)| cell.as_str());
        assert_eq!(Vec::from_iter(cells), ["hpea", "Peasant"]);
        assert_eq!(row.maybe_cell(ColumnKey::from(1)), Some("hpea"));
        assert_eq!(row.maybe_cell(ColumnKey::from(99)), None);
    }
}
