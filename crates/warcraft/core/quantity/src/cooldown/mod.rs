use domain_driven_design_application::layer::{DomainLayer, Layer};
use domain_driven_design_application::value_object::ValueObject;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Copy, Default)]
pub struct Cooldown {
    millisecond_count: u32,
}

impl Layer for Cooldown {
    type Layer = DomainLayer;
}

impl ValueObject for Cooldown {}

impl Cooldown {
    pub fn millisecond_count(&self) -> u32 {
        self.millisecond_count
    }
}

impl From<u32> for Cooldown {
    fn from(millisecond_count: u32) -> Self {
        Self { millisecond_count }
    }
}

impl From<Cooldown> for f32 {
    fn from(cooldown: Cooldown) -> Self {
        cooldown.millisecond_count as Self / 1000.0
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_cooldown_yields_its_millisecond_count() {
        let millisecond_count: u32 = 1500;

        let cooldown = Cooldown::from(millisecond_count);

        assert_eq!(cooldown.millisecond_count(), 1500);
    }

    #[test]
    fn a_cooldown_converts_into_a_float() {
        let expectation = 1.5;

        let cooldown = Cooldown::from(1500);

        assert_eq!(f32::from(cooldown), expectation);
    }
}
