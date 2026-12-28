use domain_driven_design_application::layer::{DomainLayer, Layer};
use domain_driven_design_application::value_object::ValueObject;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Copy, Default)]
pub struct Mana {
    point_count: u32,
}

impl Layer for Mana {
    type Layer = DomainLayer;
}

impl ValueObject for Mana {}

impl Mana {
    pub fn point_count(&self) -> u32 {
        self.point_count
    }

    pub fn is_zero(&self) -> bool {
        self.point_count == 0
    }
}

impl From<u32> for Mana {
    fn from(point_count: u32) -> Self {
        Self { point_count }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_mana_yields_its_point_count() {
        let point_count = 200;

        let mana = Mana::from(point_count);

        assert_eq!(mana.point_count(), 200);
    }

    #[test]
    fn the_mana_is_zero_only_without_a_positive_count() {
        let manas = [200, 0].map(Mana::from);

        let zeros = manas.map(|mana| mana.is_zero());

        assert_eq!(zeros, [false, true]);
    }
}
