mod blueprint;

use crate::attack::UnitAttack;
use crate::mana_pool::ManaPool;
use crate::regeneration_type::RegenerationType;
pub use blueprint::UnitCombatBlueprint;
use domain_driven_design_application::layer::{DomainLayer, Layer};
use domain_driven_design_application::value_object::ValueObject;
use warcraft_core_combat::DefenseType;
use warcraft_core_quantity::{Armor, RegenerationRate};

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Copy, Default)]
pub struct UnitCombat {
    blueprint: UnitCombatBlueprint,
}

impl Layer for UnitCombat {
    type Layer = DomainLayer;
}

impl ValueObject for UnitCombat {}

impl From<UnitCombatBlueprint> for UnitCombat {
    fn from(blueprint: UnitCombatBlueprint) -> Self {
        Self { blueprint }
    }
}

impl UnitCombat {
    pub fn hit_points(&self) -> u32 {
        self.blueprint.hit_points
    }

    pub fn hit_point_regeneration(&self) -> RegenerationRate {
        self.blueprint.hit_point_regeneration
    }

    pub fn regeneration_type(&self) -> RegenerationType {
        self.blueprint.regeneration_type
    }

    pub fn armor(&self) -> Armor {
        self.blueprint.armor
    }

    pub fn defense_type(&self) -> DefenseType {
        self.blueprint.defense_type
    }

    pub fn maybe_attack(&self) -> Option<UnitAttack> {
        self.blueprint.attack
    }

    pub fn maybe_mana_pool(&self) -> Option<ManaPool> {
        self.blueprint.mana_pool
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_combat_contains_every_value_of_its_blueprint() {
        let attack = UnitAttack::default();
        let mana_pool = ManaPool::from((200, RegenerationRate::from(500)));
        let blueprint = UnitCombatBlueprint {
            hit_points: 420,
            hit_point_regeneration: RegenerationRate::from(250),
            regeneration_type: RegenerationType::Night,
            armor: Armor::from(2000),
            defense_type: DefenseType::HeavyArmor,
            attack: Some(attack),
            mana_pool: Some(mana_pool),
        };

        let combat = UnitCombat::from(blueprint);

        assert_eq!(combat.hit_points(), 420);
        assert_eq!(combat.hit_point_regeneration(), RegenerationRate::from(250));
        assert_eq!(combat.regeneration_type(), RegenerationType::Night);
        assert_eq!(combat.armor(), Armor::from(2000));
        assert_eq!(combat.defense_type(), DefenseType::HeavyArmor);
        assert_eq!(combat.maybe_attack(), Some(attack));
        assert_eq!(combat.maybe_mana_pool(), Some(mana_pool));
    }
}
