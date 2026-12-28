use domain_driven_design_application::layer::{ApplicationLayer, Layer};
use extraction_core_table::row::key;
use std::fmt;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Copy)]
pub struct RowKey {
    key: key::RowKey,
}

impl Layer for RowKey {
    type Layer = ApplicationLayer;
}

impl RowKey {
    pub fn index(&self) -> usize {
        self.key.index()
    }
}

impl From<usize> for RowKey {
    fn from(index: usize) -> Self {
        let key = key::RowKey::from(index);
        Self { key }
    }
}

impl From<RowKey> for usize {
    fn from(row_key: RowKey) -> Self {
        row_key.index()
    }
}

impl From<key::RowKey> for RowKey {
    fn from(key: key::RowKey) -> Self {
        Self { key }
    }
}

impl From<RowKey> for key::RowKey {
    fn from(row_key: RowKey) -> Self {
        row_key.key
    }
}

impl PartialEq<usize> for RowKey {
    fn eq(&self, index: &usize) -> bool {
        self.index() == *index
    }
}

impl fmt::Display for RowKey {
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

        let row_key = RowKey::from(index);

        assert_eq!(row_key, index);
        assert_eq!(row_key.index(), index);
        assert_eq!(usize::from(row_key), index);
        assert_eq!(row_key.to_string(), "7");
    }
}
