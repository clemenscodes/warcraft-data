use core::fmt;
use domain_driven_design_application::layer::{DomainLayer, Layer};
use domain_driven_design_application::value_object::ValueObject;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Copy)]
pub struct ColumnKey {
    index: usize,
}

impl Layer for ColumnKey {
    type Layer = DomainLayer;
}

impl ValueObject for ColumnKey {}

impl ColumnKey {
    pub fn index(&self) -> usize {
        self.index
    }
}

impl From<usize> for ColumnKey {
    fn from(index: usize) -> Self {
        Self { index }
    }
}

impl From<ColumnKey> for usize {
    fn from(column_key: ColumnKey) -> Self {
        column_key.index
    }
}

impl PartialEq<usize> for ColumnKey {
    fn eq(&self, index: &usize) -> bool {
        self.index == *index
    }
}

impl fmt::Display for ColumnKey {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(formatter, "{}", self.index)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use alloc::string::ToString;

    #[test]
    fn a_key_yields_its_index() {
        let index = 5;

        let column_key = ColumnKey::from(index);

        assert_eq!(column_key, index);
        assert_eq!(column_key.index(), index);
        assert_eq!(usize::from(column_key), index);
        assert_eq!(column_key.to_string(), "5");
    }
}
