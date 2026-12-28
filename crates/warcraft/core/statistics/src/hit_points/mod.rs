use domain_driven_design_application::layer::{DomainLayer, Layer};
use domain_driven_design_application::value_object::ValueObject;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Copy, Default)]
pub struct HitPoints {
    point_count: u32,
}

impl Layer for HitPoints {
    type Layer = DomainLayer;
}

impl ValueObject for HitPoints {}

impl HitPoints {
    pub fn point_count(&self) -> u32 {
        self.point_count
    }
}

impl From<u32> for HitPoints {
    fn from(point_count: u32) -> Self {
        Self { point_count }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_hit_points_yields_its_point_count() {
        let point_count = 420;

        let hit_points = HitPoints::from(point_count);

        assert_eq!(hit_points.point_count(), 420);
    }
}
