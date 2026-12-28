use domain_driven_design_application::layer::{DomainLayer, Layer};
use domain_driven_design_application::value_object::ValueObject;
use warcraft_core_quantity::Multiplier;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Copy, Default)]
pub struct IntelligenceBonuses {
    mana_bonus: u32,
    regeneration_bonus: Multiplier,
}

impl Layer for IntelligenceBonuses {
    type Layer = DomainLayer;
}

impl ValueObject for IntelligenceBonuses {}

impl IntelligenceBonuses {
    pub fn mana_bonus(&self) -> u32 {
        self.mana_bonus
    }

    pub fn regeneration_bonus(&self) -> Multiplier {
        self.regeneration_bonus
    }
}

impl From<(u32, Multiplier)> for IntelligenceBonuses {
    fn from((mana_bonus, regeneration_bonus): (u32, Multiplier)) -> Self {
        Self {
            mana_bonus,
            regeneration_bonus,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_bonuses_of_intelligence_contain_the_bonus_of_every_value() {
        let mana_bonus: u32 = 15;
        let regeneration_bonus = Multiplier::from(60);

        let bonuses = IntelligenceBonuses::from((mana_bonus, regeneration_bonus));

        assert_eq!(bonuses.mana_bonus(), 15);
        assert_eq!(bonuses.regeneration_bonus(), Multiplier::from(60));
    }
}
