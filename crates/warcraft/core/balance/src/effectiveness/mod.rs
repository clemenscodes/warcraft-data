use domain_driven_design_application::layer::{DomainLayer, Layer};
use domain_driven_design_application::value_object::ValueObject;
use warcraft_core_combat::DefenseType;
use warcraft_core_quantity::Multiplier;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Copy)]
pub struct DamageEffectiveness {
    multipliers: [Multiplier; 8],
}

impl Layer for DamageEffectiveness {
    type Layer = DomainLayer;
}

impl ValueObject for DamageEffectiveness {}

impl DamageEffectiveness {
    pub fn multipliers(&self) -> [Multiplier; 8] {
        self.multipliers
    }

    pub fn resolve_multiplier(&self, defense_type: DefenseType) -> Multiplier {
        let [
            light_armor,
            medium_armor,
            heavy_armor,
            fortification,
            normal_armor,
            hero_armor,
            divine_armor,
            absence,
        ] = self.multipliers;
        match defense_type {
            DefenseType::LightArmor => light_armor,
            DefenseType::MediumArmor => medium_armor,
            DefenseType::HeavyArmor => heavy_armor,
            DefenseType::Fortification => fortification,
            DefenseType::NormalArmor => normal_armor,
            DefenseType::HeroArmor => hero_armor,
            DefenseType::DivineArmor => divine_armor,
            DefenseType::Absence => absence,
        }
    }
}

impl From<[Multiplier; 8]> for DamageEffectiveness {
    fn from(multipliers: [Multiplier; 8]) -> Self {
        Self { multipliers }
    }
}

impl Default for DamageEffectiveness {
    fn default() -> Self {
        let multiplier = Multiplier::from(1000);
        let multipliers = [multiplier; 8];
        Self { multipliers }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_defense_type_has_the_multiplier_in_its_position_of_the_table() {
        let expectation = [1, 2, 3, 4, 5, 6, 7, 8].map(Multiplier::from);
        let effectiveness = DamageEffectiveness::from(expectation);
        let defense_types = [
            DefenseType::LightArmor,
            DefenseType::MediumArmor,
            DefenseType::HeavyArmor,
            DefenseType::Fortification,
            DefenseType::NormalArmor,
            DefenseType::HeroArmor,
            DefenseType::DivineArmor,
            DefenseType::Absence,
        ];

        let multipliers = defense_types
            .map(|defense_type| effectiveness.resolve_multiplier(defense_type));

        assert_eq!(multipliers, expectation);
        assert_eq!(effectiveness.multipliers(), expectation);
    }

    #[test]
    fn the_default_effectiveness_is_the_full_damage_against_every_defense_type() {
        let effectiveness = DamageEffectiveness::default();

        let multipliers = effectiveness.multipliers();

        assert_eq!(multipliers, [Multiplier::from(1000); 8]);
    }
}
