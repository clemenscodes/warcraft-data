use domain_driven_design_application::layer::{DomainLayer, Layer};
use domain_driven_design_application::value_object::ValueObject;
use warcraft_core_quantity::Multiplier;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Copy, Default)]
pub struct StrengthBonuses {
    attack_bonus: Multiplier,
    hit_point_bonus: u32,
    regeneration_bonus: Multiplier,
}

impl Layer for StrengthBonuses {
    type Layer = DomainLayer;
}

impl ValueObject for StrengthBonuses {}

impl StrengthBonuses {
    pub fn attack_bonus(&self) -> Multiplier {
        self.attack_bonus
    }

    pub fn hit_point_bonus(&self) -> u32 {
        self.hit_point_bonus
    }

    pub fn regeneration_bonus(&self) -> Multiplier {
        self.regeneration_bonus
    }
}

impl From<(Multiplier, u32, Multiplier)> for StrengthBonuses {
    fn from(
        (attack_bonus, hit_point_bonus, regeneration_bonus): (Multiplier, u32, Multiplier),
    ) -> Self {
        Self {
            attack_bonus,
            hit_point_bonus,
            regeneration_bonus,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_bonuses_of_strength_contain_the_bonus_of_every_value() {
        let attack_bonus = Multiplier::from(1000);
        let hit_point_bonus: u32 = 25;
        let regeneration_bonus = Multiplier::from(50);

        let bonuses = StrengthBonuses::from((attack_bonus, hit_point_bonus, regeneration_bonus));

        assert_eq!(bonuses.attack_bonus(), Multiplier::from(1000));
        assert_eq!(bonuses.hit_point_bonus(), 25);
        assert_eq!(bonuses.regeneration_bonus(), Multiplier::from(50));
    }
}
