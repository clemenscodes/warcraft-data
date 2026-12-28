use domain_driven_design_application::layer::{DomainLayer, Layer};
use domain_driven_design_application::value_object::ValueObject;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Copy, Default)]
pub struct Armor {
    thousandth_count: i32,
}

impl Layer for Armor {
    type Layer = DomainLayer;
}

impl ValueObject for Armor {}

impl Armor {
    pub fn thousandth_count(&self) -> i32 {
        self.thousandth_count
    }
}

impl From<i32> for Armor {
    fn from(thousandth_count: i32) -> Self {
        Self { thousandth_count }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_armor_yields_its_thousandth_count() {
        let thousandth_count: i32 = 1500;

        let armor = Armor::from(thousandth_count);

        assert_eq!(armor.thousandth_count(), 1500);
    }

    #[test]
    fn an_armor_can_be_negative() {
        let thousandth_count = -2000;

        let armor = Armor::from(thousandth_count);

        assert_eq!(armor.thousandth_count(), -2000);
    }

    #[test]
    fn two_armors_of_the_same_thousandths_are_equal() {
        let thousandth_count = 500;

        let [armor, expectation] = [thousandth_count; 2].map(Armor::from);

        assert_eq!(armor, expectation);
    }
}
