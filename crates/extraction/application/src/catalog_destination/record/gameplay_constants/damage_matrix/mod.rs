use domain_driven_design_application::layer::{ApplicationLayer, Layer};
use extraction_core_record::gameplay_constants::damage_matrix;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Copy)]
pub struct DamageMatrix {
    pub normal_attack: [u32; 8],
    pub pierce_attack: [u32; 8],
    pub siege_attack: [u32; 8],
    pub magic_attack: [u32; 8],
    pub chaos_attack: [u32; 8],
    pub spell_attack: [u32; 8],
    pub hero_attack: [u32; 8],
}

impl Layer for DamageMatrix {
    type Layer = ApplicationLayer;
}

impl From<damage_matrix::DamageMatrix> for DamageMatrix {
    fn from(record: damage_matrix::DamageMatrix) -> Self {
        let damage_matrix::DamageMatrix {
            normal_attack,
            pierce_attack,
            siege_attack,
            magic_attack,
            chaos_attack,
            spell_attack,
            hero_attack,
        } = record;
        let count_thousandths = |effectiveness: damage_matrix::DamageEffectiveness| {
            let multipliers = effectiveness.multipliers;
            multipliers.map(|multiplier| multiplier.thousandth_count())
        };
        Self {
            normal_attack: count_thousandths(normal_attack),
            pierce_attack: count_thousandths(pierce_attack),
            siege_attack: count_thousandths(siege_attack),
            magic_attack: count_thousandths(magic_attack),
            chaos_attack: count_thousandths(chaos_attack),
            spell_attack: count_thousandths(spell_attack),
            hero_attack: count_thousandths(hero_attack),
        }
    }
}
