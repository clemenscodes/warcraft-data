use domain_driven_design_application::layer::{DomainLayer, Layer};

#[derive(Clone, Debug, PartialEq, PartialOrd, Copy, Default)]
pub struct DamageRate {
    figure: f32,
}

impl Layer for DamageRate {
    type Layer = DomainLayer;
}

impl DamageRate {
    pub fn figure(&self) -> f32 {
        self.figure
    }
}

impl From<f32> for DamageRate {
    fn from(figure: f32) -> Self {
        Self { figure }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_rate_yields_its_figure() {
        let figure = 18.5;

        let damage_rate = DamageRate::from(figure);

        assert_eq!(damage_rate.figure(), 18.5);
    }
}
