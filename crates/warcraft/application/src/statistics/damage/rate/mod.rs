use domain_driven_design_application::layer::{ApplicationLayer, Layer};
use domain_driven_design_application::read_model::ReadModel;

#[derive(Clone, Debug, PartialEq, PartialOrd, Copy, Default)]
pub struct DamageRate {
    rate: warcraft_core_statistics::DamageRate,
}

impl Layer for DamageRate {
    type Layer = ApplicationLayer;
}

impl ReadModel for DamageRate {}

impl DamageRate {
    pub fn figure(&self) -> f32 {
        self.rate.figure()
    }
}

impl From<f32> for DamageRate {
    fn from(figure: f32) -> Self {
        let rate = warcraft_core_statistics::DamageRate::from(figure);
        Self { rate }
    }
}

impl From<warcraft_core_statistics::DamageRate> for DamageRate {
    fn from(rate: warcraft_core_statistics::DamageRate) -> Self {
        Self { rate }
    }
}
