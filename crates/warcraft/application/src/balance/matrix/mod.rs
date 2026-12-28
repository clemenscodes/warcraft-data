use domain_driven_design_application::layer::{ApplicationLayer, Layer};
use domain_driven_design_application::read_model::ReadModel;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Copy, Default)]
pub struct DamageMatrix {
    matrix: warcraft_core_balance::DamageMatrix,
}

impl Layer for DamageMatrix {
    type Layer = ApplicationLayer;
}

impl ReadModel for DamageMatrix {}

impl From<warcraft_core_balance::DamageMatrix> for DamageMatrix {
    fn from(matrix: warcraft_core_balance::DamageMatrix) -> Self {
        Self { matrix }
    }
}

impl From<DamageMatrix> for warcraft_core_balance::DamageMatrix {
    fn from(damage_matrix: DamageMatrix) -> Self {
        damage_matrix.matrix
    }
}
