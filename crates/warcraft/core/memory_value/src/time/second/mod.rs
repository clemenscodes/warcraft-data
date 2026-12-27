use domain_driven_design_core::layer::{DomainLayer, Layer};
use domain_driven_design_core::value_object::ValueObject;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Copy, Default)]
pub struct Seconds {
    count: u32,
}

impl Layer for Seconds {
    type Layer = DomainLayer;
}

impl ValueObject for Seconds {}

impl Seconds {
    pub fn count(&self) -> u32 {
        self.count
    }
}

impl From<u32> for Seconds {
    fn from(count: u32) -> Self {
        Self { count }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn seconds_yield_their_count() {
        let seconds = Seconds::from(5);

        let count = seconds.count();

        assert_eq!(count, 5);
    }
}
