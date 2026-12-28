use domain_driven_design_application::layer::{ApplicationLayer, Layer};
use extraction_core_table::column::key;
use std::fmt;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Copy)]
pub struct ColumnKey {
    key: key::ColumnKey,
}

impl Layer for ColumnKey {
    type Layer = ApplicationLayer;
}

impl ColumnKey {
    pub fn index(&self) -> usize {
        self.key.index()
    }
}

impl From<usize> for ColumnKey {
    fn from(index: usize) -> Self {
        let key = key::ColumnKey::from(index);
        Self { key }
    }
}

impl From<ColumnKey> for usize {
    fn from(column_key: ColumnKey) -> Self {
        column_key.index()
    }
}

impl From<key::ColumnKey> for ColumnKey {
    fn from(key: key::ColumnKey) -> Self {
        Self { key }
    }
}

impl From<ColumnKey> for key::ColumnKey {
    fn from(column_key: ColumnKey) -> Self {
        column_key.key
    }
}

impl PartialEq<usize> for ColumnKey {
    fn eq(&self, index: &usize) -> bool {
        self.index() == *index
    }
}

impl fmt::Display for ColumnKey {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        fmt::Display::fmt(&self.key, formatter)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_key_yields_its_index() {
        let index = 7;

        let column_key = ColumnKey::from(index);

        assert_eq!(column_key, index);
        assert_eq!(column_key.index(), index);
        assert_eq!(usize::from(column_key), index);
        assert_eq!(column_key.to_string(), "7");
    }
}
