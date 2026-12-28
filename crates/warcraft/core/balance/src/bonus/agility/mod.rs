use domain_driven_design_application::layer::{DomainLayer, Layer};
use domain_driven_design_application::value_object::ValueObject;
use warcraft_core_quantity::Multiplier;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Copy, Default)]
pub struct AgilityBonuses {
    defense_bonus: Multiplier,
    attack_speed_bonus: Multiplier,
}

impl Layer for AgilityBonuses {
    type Layer = DomainLayer;
}

impl ValueObject for AgilityBonuses {}

impl AgilityBonuses {
    pub fn defense_bonus(&self) -> Multiplier {
        self.defense_bonus
    }

    pub fn attack_speed_bonus(&self) -> Multiplier {
        self.attack_speed_bonus
    }
}

impl From<(Multiplier, Multiplier)> for AgilityBonuses {
    fn from((defense_bonus, attack_speed_bonus): (Multiplier, Multiplier)) -> Self {
        Self {
            defense_bonus,
            attack_speed_bonus,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_bonuses_of_agility_contain_the_bonus_of_every_value() {
        let defense_bonus = Multiplier::from(300);
        let attack_speed_bonus = Multiplier::from(20);

        let bonuses = AgilityBonuses::from((defense_bonus, attack_speed_bonus));

        assert_eq!(bonuses.defense_bonus(), Multiplier::from(300));
        assert_eq!(bonuses.attack_speed_bonus(), Multiplier::from(20));
    }
}
