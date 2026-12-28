use core::fmt;
use domain_driven_design_application::layer::{DomainLayer, Layer};
use domain_driven_design_application::value_object::ValueObject;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Copy)]
pub struct RowKey {
    index: usize,
}

impl Layer for RowKey {
    type Layer = DomainLayer;
}

impl ValueObject for RowKey {}

impl RowKey {
    pub fn index(&self) -> usize {
        self.index
    }
}

impl From<usize> for RowKey {
    fn from(index: usize) -> Self {
        Self { index }
    }
}

impl From<RowKey> for usize {
    fn from(row_key: RowKey) -> Self {
        row_key.index
    }
}

impl PartialEq<usize> for RowKey {
    fn eq(&self, index: &usize) -> bool {
        self.index == *index
    }
}

impl fmt::Display for RowKey {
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
        let index = 7;

        let row_key = RowKey::from(index);

        assert_eq!(row_key, index);
        assert_eq!(row_key.index(), index);
        assert_eq!(usize::from(row_key), index);
        assert_eq!(row_key.to_string(), "7");
    }
}
