use domain_driven_design_application::layer::{ApplicationLayer, Layer};
use domain_driven_design_application::read_model::ReadModel;

#[derive(Clone, Debug, PartialEq, PartialOrd, Copy, Default)]
pub struct ManaRegeneration {
    regeneration: warcraft_core_statistics::ManaRegeneration,
}

impl Layer for ManaRegeneration {
    type Layer = ApplicationLayer;
}

impl ReadModel for ManaRegeneration {}

impl ManaRegeneration {
    pub fn figure(&self) -> f32 {
        self.regeneration.figure()
    }

    pub fn is_zero(&self) -> bool {
        self.regeneration.is_zero()
    }
}

impl From<f32> for ManaRegeneration {
    fn from(figure: f32) -> Self {
        let regeneration = warcraft_core_statistics::ManaRegeneration::from(figure);
        Self { regeneration }
    }
}

impl From<warcraft_core_statistics::ManaRegeneration> for ManaRegeneration {
    fn from(regeneration: warcraft_core_statistics::ManaRegeneration) -> Self {
        Self { regeneration }
    }
}
