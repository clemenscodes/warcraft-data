use domain_driven_design_application::layer::{DomainLayer, Layer};

#[derive(Clone, Debug, PartialEq, PartialOrd, Copy, Default)]
pub struct ManaRegeneration {
    figure: f32,
}

impl Layer for ManaRegeneration {
    type Layer = DomainLayer;
}

impl ManaRegeneration {
    pub fn figure(&self) -> f32 {
        self.figure
    }

    pub fn is_zero(&self) -> bool {
        self.figure <= 0.0
    }
}

impl From<f32> for ManaRegeneration {
    fn from(figure: f32) -> Self {
        Self { figure }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_regeneration_yields_its_figure() {
        let figure = 0.5;

        let regeneration = ManaRegeneration::from(figure);

        assert_eq!(regeneration.figure(), 0.5);
    }

    #[test]
    fn a_regeneration_is_zero_only_without_a_positive_figure() {
        let regenerations = [0.5, 0.0, -1.0].map(ManaRegeneration::from);

        let zeros = regenerations.map(|regeneration| regeneration.is_zero());

        assert_eq!(zeros, [false, true, true]);
    }
}
