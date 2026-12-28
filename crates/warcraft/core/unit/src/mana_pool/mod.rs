use domain_driven_design_application::layer::{DomainLayer, Layer};
use domain_driven_design_application::value_object::ValueObject;
use warcraft_core_quantity::RegenerationRate;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Copy, Default)]
pub struct ManaPool {
    mana: u32,
    regeneration: RegenerationRate,
}

impl Layer for ManaPool {
    type Layer = DomainLayer;
}

impl ValueObject for ManaPool {}

impl ManaPool {
    pub fn mana(&self) -> u32 {
        self.mana
    }

    pub fn regeneration(&self) -> RegenerationRate {
        self.regeneration
    }
}

impl From<(u32, RegenerationRate)> for ManaPool {
    fn from((mana, regeneration): (u32, RegenerationRate)) -> Self {
        Self { mana, regeneration }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_pool_contains_its_mana_and_its_regeneration() {
        let mana = 200;
        let regeneration = RegenerationRate::from(500);

        let mana_pool = ManaPool::from((mana, regeneration));

        assert_eq!(mana_pool.mana(), 200);
        assert_eq!(mana_pool.regeneration(), RegenerationRate::from(500));
    }
}
