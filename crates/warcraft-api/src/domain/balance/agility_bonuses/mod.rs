//! [`AgilityBonuses`]: the per-point bonuses a hero's Agility attribute grants.

use crate::domain::quantity::Multiplier;
use stack_domain_driven_design_core::layer::DomainLayer;
use stack_domain_driven_design_core::layer::Layer;
use stack_domain_driven_design_core::value_object::ValueObject;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct AgilityBonuses {
    defense_bonus: Multiplier,
    attack_speed_bonus: Multiplier,
}

impl AgilityBonuses {
    pub const fn new(defense_bonus: Multiplier, attack_speed_bonus: Multiplier) -> Self {
        Self {
            defense_bonus,
            attack_speed_bonus,
        }
    }

    pub fn defense_bonus(&self) -> Multiplier {
        self.defense_bonus
    }

    pub fn attack_speed_bonus(&self) -> Multiplier {
        self.attack_speed_bonus
    }
}

// DDD role: immutable, equality-by-value → Value Object.
impl Layer for AgilityBonuses {
    type Layer = DomainLayer;
}
impl ValueObject for AgilityBonuses {}
