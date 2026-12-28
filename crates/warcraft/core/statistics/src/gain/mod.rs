use domain_driven_design_application::layer::{DomainLayer, Layer};

#[derive(Clone, Debug, PartialEq, PartialOrd, Copy, Default)]
pub struct Gain {
    figure: f32,
}

impl Layer for Gain {
    type Layer = DomainLayer;
}

impl Gain {
    pub fn figure(&self) -> f32 {
        self.figure
    }

    pub fn is_zero(&self) -> bool {
        self.figure <= 0.0
    }
}

impl From<f32> for Gain {
    fn from(figure: f32) -> Self {
        Self { figure }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_gain_yields_its_figure() {
        let figure = 2.7;

        let gain = Gain::from(figure);

        assert_eq!(gain.figure(), 2.7);
    }

    #[test]
    fn a_gain_is_zero_only_without_a_positive_figure() {
        let gains = [2.7, 0.0, -1.0].map(Gain::from);

        let zeros = gains.map(|gain| gain.is_zero());

        assert_eq!(zeros, [false, true, true]);
    }
}
