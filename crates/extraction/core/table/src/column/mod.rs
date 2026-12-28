pub mod key;

use alloc::collections::BTreeMap;
use alloc::collections::btree_map;
use alloc::string::String;
use domain_driven_design_application::layer::{DomainLayer, Layer};
use domain_driven_design_application::value_object::ValueObject;
use key::ColumnKey;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Default)]
pub struct Columns {
    names: BTreeMap<ColumnKey, String>,
    keys: BTreeMap<String, ColumnKey>,
}

impl Layer for Columns {
    type Layer = DomainLayer;
}

impl ValueObject for Columns {}

impl Columns {
    pub fn maybe_name(&self, column_key: ColumnKey) -> Option<&str> {
        self.names.get(&column_key).map(String::as_str)
    }

    pub fn maybe_key(&self, column_name: &str) -> Option<ColumnKey> {
        self.keys.get(column_name).copied()
    }
}

impl FromIterator<(ColumnKey, String)> for Columns {
    fn from_iter<Names: IntoIterator<Item = (ColumnKey, String)>>(column_names: Names) -> Self {
        let names = BTreeMap::from_iter(column_names);
        let column_keys = names
            .iter()
            .map(|(column_key, column_name)| (column_name.clone(), *column_key));
        let keys = BTreeMap::from_iter(column_keys);
        Self { names, keys }
    }
}

impl FromIterator<Columns> for Columns {
    fn from_iter<Sequence: IntoIterator<Item = Columns>>(sequence: Sequence) -> Self {
        let mut names = BTreeMap::new();
        let mut keys = BTreeMap::new();
        for columns in sequence {
            names.extend(columns.names);
            keys.extend(columns.keys);
        }
        Self { names, keys }
    }
}

impl<'name> IntoIterator for &'name Columns {
    type Item = (&'name ColumnKey, &'name String);
    type IntoIter = btree_map::Iter<'name, ColumnKey, String>;

    fn into_iter(self) -> Self::IntoIter {
        self.names.iter()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use alloc::vec::Vec;

    mod fixture {
        use super::*;

        pub(super) fn columns_factory(names: [(usize, &str); 2]) -> Columns {
            let column_names = names.map(|(index, name)| {
                let column_key = ColumnKey::from(index);
                (column_key, String::from(name))
            });
            Columns::from_iter(column_names)
        }
    }

    #[test]
    fn a_column_is_reached_by_its_key_and_by_its_name() {
        let columns = fixture::columns_factory([(1, "unitID"), (2, "name")]);

        let column_keys = ["unitID", "name", "race"].map(|name| columns.maybe_key(name));

        let expectation = [Some(ColumnKey::from(1)), Some(ColumnKey::from(2)), None];
        assert_eq!(column_keys, expectation);
        assert_eq!(columns.maybe_name(ColumnKey::from(1)), Some("unitID"));
        assert_eq!(columns.maybe_name(ColumnKey::from(2)), Some("name"));
        assert_eq!(columns.maybe_name(ColumnKey::from(3)), None);
    }

    #[test]
    fn the_last_of_two_columns_with_a_name_has_that_name() {
        let columns = fixture::columns_factory([(1, "name"), (2, "name")]);

        let column_key = columns.maybe_key("name");

        assert_eq!(column_key, Some(ColumnKey::from(2)));
        assert_eq!(columns.into_iter().count(), 2);
    }

    #[test]
    fn a_name_of_the_first_columns_still_reaches_its_column_after_a_merge() {
        let sequence = [
            fixture::columns_factory([(1, "unitID"), (2, "name")]),
            fixture::columns_factory([(1, "race"), (3, "level")]),
        ];

        let columns = Columns::from_iter(sequence);

        let names = columns.into_iter().map(|(_, name)| name.as_str());
        assert_eq!(Vec::from_iter(names), ["race", "name", "level"]);
        assert_eq!(columns.maybe_key("unitID"), Some(ColumnKey::from(1)));
        assert_eq!(columns.maybe_key("race"), Some(ColumnKey::from(1)));
    }
}
