use domain_driven_design_application::layer::{ApplicationLayer, Layer};
use domain_driven_design_application::read_model::ReadModel;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Copy, Default)]
pub struct HitPoints {
    hit_points: warcraft_core_statistics::HitPoints,
}

impl Layer for HitPoints {
    type Layer = ApplicationLayer;
}

impl ReadModel for HitPoints {}

impl HitPoints {
    pub fn point_count(&self) -> u32 {
        self.hit_points.point_count()
    }
}

impl From<u32> for HitPoints {
    fn from(point_count: u32) -> Self {
        let hit_points = warcraft_core_statistics::HitPoints::from(point_count);
        Self { hit_points }
    }
}

impl From<warcraft_core_statistics::HitPoints> for HitPoints {
    fn from(hit_points: warcraft_core_statistics::HitPoints) -> Self {
        Self { hit_points }
    }
}
