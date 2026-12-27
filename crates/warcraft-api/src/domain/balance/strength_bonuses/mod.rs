//! [`StrengthBonuses`]: the per-point bonuses a hero's Strength attribute grants.

use crate::domain::quantity::Multiplier;
use stack_domain_driven_design_core::layer::DomainLayer;
use stack_domain_driven_design_core::layer::Layer;
use stack_domain_driven_design_core::value_object::ValueObject;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct StrengthBonuses {
    attack_bonus: Multiplier,
    hit_point_bonus: u32,
    regen_bonus: Multiplier,
}

impl StrengthBonuses {
    pub const fn new(
        attack_bonus: Multiplier,
        hit_point_bonus: u32,
        regen_bonus: Multiplier,
    ) -> Self {
        Self {
            attack_bonus,
            hit_point_bonus,
            regen_bonus,
        }
    }

    pub fn attack_bonus(&self) -> Multiplier {
        self.attack_bonus
    }

    pub fn hit_point_bonus(&self) -> u32 {
        self.hit_point_bonus
    }

    pub fn regen_bonus(&self) -> Multiplier {
        self.regen_bonus
    }
}

// DDD role: immutable, equality-by-value → Value Object.
impl Layer for StrengthBonuses {
    type Layer = DomainLayer;
}
impl ValueObject for StrengthBonuses {}
