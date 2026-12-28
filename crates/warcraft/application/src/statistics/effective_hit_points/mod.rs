use domain_driven_design_application::layer::{ApplicationLayer, Layer};
use domain_driven_design_application::read_model::ReadModel;

#[derive(Clone, Debug, PartialEq, PartialOrd, Copy, Default)]
pub struct EffectiveHitPoints {
    hit_points: warcraft_core_statistics::EffectiveHitPoints,
}

impl Layer for EffectiveHitPoints {
    type Layer = ApplicationLayer;
}

impl ReadModel for EffectiveHitPoints {}

impl EffectiveHitPoints {
    pub fn figure(&self) -> f32 {
        self.hit_points.figure()
    }
}

impl From<warcraft_core_statistics::EffectiveHitPoints> for EffectiveHitPoints {
    fn from(hit_points: warcraft_core_statistics::EffectiveHitPoints) -> Self {
        Self { hit_points }
    }
}
