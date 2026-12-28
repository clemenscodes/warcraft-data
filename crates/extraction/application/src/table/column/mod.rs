pub mod key;

use domain_driven_design_application::layer::{ApplicationLayer, Layer};
use extraction_core_table::column;
use key::ColumnKey;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Copy)]
pub struct Columns<'table> {
    content: &'table column::Columns,
}

impl Layer for Columns<'_> {
    type Layer = ApplicationLayer;
}

impl<'table> Columns<'table> {
    pub fn maybe_name(&self, column_key: ColumnKey) -> Option<&'table str> {
        let key = column::key::ColumnKey::from(column_key);
        self.content.maybe_name(key)
    }

    pub fn maybe_key(&self, column_name: &str) -> Option<ColumnKey> {
        self.content.maybe_key(column_name).map(ColumnKey::from)
    }

    pub fn names(&self) -> impl Iterator<Item = (ColumnKey, &'table str)> {
        let names = self.content.into_iter();
        names.map(|(column_key, name)| (ColumnKey::from(*column_key), name.as_str()))
    }
}

impl<'table> From<&'table column::Columns> for Columns<'table> {
    fn from(content: &'table column::Columns) -> Self {
        Self { content }
    }
}

#[cfg(test)]
mod tests {
    use crate::table::Table;
    use crate::table::column::key::ColumnKey;

    #[test]
    fn a_column_is_reached_by_its_key_and_by_its_name() {
        let table = Table::from("C;X1;Y1;K\"unitID\"\nC;X2;Y1;K\"name\"");

        let columns = table.columns();

        let names = [1, 2]
            .map(ColumnKey::from)
            .map(|key| columns.maybe_name(key));
        assert_eq!(names, [Some("unitID"), Some("name")]);
        assert_eq!(columns.maybe_key("name"), Some(ColumnKey::from(2)));
        assert_eq!(columns.maybe_key("race"), None);
        let expectation = [(ColumnKey::from(1), "unitID"), (ColumnKey::from(2), "name")];
        assert_eq!(Vec::from_iter(columns.names()), expectation);
    }
}
