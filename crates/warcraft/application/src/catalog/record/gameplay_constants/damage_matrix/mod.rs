use domain_driven_design_application::layer::{ApplicationLayer, Layer};
use warcraft_core_balance::{DamageEffectiveness, DamageMatrix, DamageMatrixBlueprint};
use warcraft_core_quantity::Multiplier;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Copy)]
pub struct DamageMatrixRecord {
    pub normal_attack: [u32; 8],
    pub pierce_attack: [u32; 8],
    pub siege_attack: [u32; 8],
    pub magic_attack: [u32; 8],
    pub chaos_attack: [u32; 8],
    pub spell_attack: [u32; 8],
    pub hero_attack: [u32; 8],
}

impl Layer for DamageMatrixRecord {
    type Layer = ApplicationLayer;
}

impl From<DamageMatrix> for DamageMatrixRecord {
    fn from(damage_matrix: DamageMatrix) -> Self {
        let resolve_counts = |effectiveness: DamageEffectiveness| {
            let multipliers = effectiveness.multipliers();
            multipliers.map(|multiplier| multiplier.thousandth_count())
        };
        Self {
            normal_attack: resolve_counts(damage_matrix.normal_attack()),
            pierce_attack: resolve_counts(damage_matrix.pierce_attack()),
            siege_attack: resolve_counts(damage_matrix.siege_attack()),
            magic_attack: resolve_counts(damage_matrix.magic_attack()),
            chaos_attack: resolve_counts(damage_matrix.chaos_attack()),
            spell_attack: resolve_counts(damage_matrix.spell_attack()),
            hero_attack: resolve_counts(damage_matrix.hero_attack()),
        }
    }
}

impl From<DamageMatrixRecord> for DamageMatrix {
    fn from(record: DamageMatrixRecord) -> Self {
        let DamageMatrixRecord {
            normal_attack,
            pierce_attack,
            siege_attack,
            magic_attack,
            chaos_attack,
            spell_attack,
            hero_attack,
        } = record;
        let resolve_effectiveness = |thousandth_counts: [u32; 8]| {
            let multipliers = thousandth_counts.map(Multiplier::from);
            DamageEffectiveness::from(multipliers)
        };
        Self::from(DamageMatrixBlueprint {
            normal_attack: resolve_effectiveness(normal_attack),
            pierce_attack: resolve_effectiveness(pierce_attack),
            siege_attack: resolve_effectiveness(siege_attack),
            magic_attack: resolve_effectiveness(magic_attack),
            chaos_attack: resolve_effectiveness(chaos_attack),
            spell_attack: resolve_effectiveness(spell_attack),
            hero_attack: resolve_effectiveness(hero_attack),
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_damage_matrix_reads_back_from_its_record() {
        let record = DamageMatrixRecord {
            normal_attack: [11, 12, 13, 14, 15, 16, 17, 18],
            pierce_attack: [21, 22, 23, 24, 25, 26, 27, 28],
            siege_attack: [31, 32, 33, 34, 35, 36, 37, 38],
            magic_attack: [41, 42, 43, 44, 45, 46, 47, 48],
            chaos_attack: [51, 52, 53, 54, 55, 56, 57, 58],
            spell_attack: [61, 62, 63, 64, 65, 66, 67, 68],
            hero_attack: [71, 72, 73, 74, 75, 76, 77, 78],
        };

        let counterpart = DamageMatrix::from(record);

        assert_eq!(DamageMatrixRecord::from(counterpart), record);
    }
}
