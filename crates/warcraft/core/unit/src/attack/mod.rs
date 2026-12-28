mod blueprint;

pub use blueprint::UnitAttackBlueprint;
use domain_driven_design_application::layer::{DomainLayer, Layer};
use domain_driven_design_application::value_object::ValueObject;
use warcraft_core_combat::{AttackType, WeaponType};
use warcraft_core_quantity::Cooldown;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Copy, Default)]
pub struct UnitAttack {
    blueprint: UnitAttackBlueprint,
}

impl Layer for UnitAttack {
    type Layer = DomainLayer;
}

impl ValueObject for UnitAttack {}

impl From<UnitAttackBlueprint> for UnitAttack {
    fn from(blueprint: UnitAttackBlueprint) -> Self {
        Self { blueprint }
    }
}

impl UnitAttack {
    pub fn minimum_damage(&self) -> u32 {
        self.blueprint.minimum_damage
    }

    pub fn maximum_damage(&self) -> u32 {
        self.blueprint.maximum_damage
    }

    pub fn range(&self) -> u32 {
        self.blueprint.range
    }

    pub fn cooldown(&self) -> Cooldown {
        self.blueprint.cooldown
    }

    pub fn attack_type(&self) -> AttackType {
        self.blueprint.attack_type
    }

    pub fn weapon_type(&self) -> WeaponType {
        self.blueprint.weapon_type
    }

    pub fn targets_ground(&self) -> bool {
        self.blueprint.weapon_type.targets_ground()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_attack_contains_every_value_of_its_blueprint() {
        let blueprint = UnitAttackBlueprint {
            minimum_damage: 50,
            maximum_damage: 60,
            range: 1000,
            cooldown: Cooldown::from(2000),
            attack_type: AttackType::SiegeAttack,
            weapon_type: WeaponType::Artillery,
        };

        let attack = UnitAttack::from(blueprint);

        assert_eq!(attack.minimum_damage(), 50);
        assert_eq!(attack.maximum_damage(), 60);
        assert_eq!(attack.range(), 1000);
        assert_eq!(attack.cooldown(), Cooldown::from(2000));
        assert_eq!(attack.attack_type(), AttackType::SiegeAttack);
        assert_eq!(attack.weapon_type(), WeaponType::Artillery);
    }

    #[test]
    fn the_weapon_decides_whether_an_attack_targets_the_ground() {
        let attacks = [WeaponType::Artillery, WeaponType::NormalWeapon].map(|weapon_type| {
            UnitAttack::from(UnitAttackBlueprint {
                weapon_type,
                ..UnitAttackBlueprint::default()
            })
        });

        let targets = attacks.map(|attack| attack.targets_ground());

        assert_eq!(targets, [true, false]);
    }
}
