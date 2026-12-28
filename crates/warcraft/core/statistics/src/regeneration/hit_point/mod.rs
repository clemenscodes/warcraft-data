use domain_driven_design_application::layer::{DomainLayer, Layer};
use warcraft_core_unit::RegenerationType;

#[derive(Clone, Debug, PartialEq, PartialOrd, Copy, Default)]
pub struct HitPointRegeneration {
    figure: f32,
    regeneration_type: RegenerationType,
}

impl Layer for HitPointRegeneration {
    type Layer = DomainLayer;
}

impl HitPointRegeneration {
    pub fn figure(&self) -> f32 {
        self.figure
    }

    pub fn regeneration_type(&self) -> RegenerationType {
        self.regeneration_type
    }

    pub fn is_zero(&self) -> bool {
        self.figure <= 0.0
    }
}

impl From<(f32, RegenerationType)> for HitPointRegeneration {
    fn from((figure, regeneration_type): (f32, RegenerationType)) -> Self {
        Self {
            figure,
            regeneration_type,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_regeneration_contains_its_figure_and_its_type() {
        let figure = 0.25;
        let regeneration_type = RegenerationType::Night;

        let regeneration = HitPointRegeneration::from((figure, regeneration_type));

        assert_eq!(regeneration.figure(), 0.25);
        assert_eq!(regeneration.regeneration_type(), RegenerationType::Night);
    }

    #[test]
    fn a_regeneration_is_zero_only_without_a_positive_figure() {
        let regenerations = [0.25, 0.0, -1.0]
            .map(|figure| HitPointRegeneration::from((figure, RegenerationType::AnyTime)));

        let zeros = regenerations.map(|regeneration| regeneration.is_zero());

        assert_eq!(zeros, [false, true, true]);
    }
}
