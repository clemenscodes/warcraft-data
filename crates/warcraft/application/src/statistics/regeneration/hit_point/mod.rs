use crate::unit::RegenerationType;
use domain_driven_design_application::layer::{ApplicationLayer, Layer};
use domain_driven_design_application::read_model::ReadModel;

#[derive(Clone, Debug, PartialEq, PartialOrd, Copy, Default)]
pub struct HitPointRegeneration {
    regeneration: warcraft_core_statistics::HitPointRegeneration,
}

impl Layer for HitPointRegeneration {
    type Layer = ApplicationLayer;
}

impl ReadModel for HitPointRegeneration {}

impl HitPointRegeneration {
    pub fn figure(&self) -> f32 {
        self.regeneration.figure()
    }

    pub fn regeneration_type(&self) -> RegenerationType {
        RegenerationType::from(self.regeneration.regeneration_type())
    }

    pub fn is_zero(&self) -> bool {
        self.regeneration.is_zero()
    }
}

impl From<warcraft_core_statistics::HitPointRegeneration> for HitPointRegeneration {
    fn from(regeneration: warcraft_core_statistics::HitPointRegeneration) -> Self {
        Self { regeneration }
    }
}
