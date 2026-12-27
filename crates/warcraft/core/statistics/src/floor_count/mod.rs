use domain_driven_design_core::layer::{DomainLayer, Layer};
use domain_driven_design_core::value_object::ValueObject;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Copy, Default)]
pub struct FloorCount {
    count: u32,
}

impl Layer for FloorCount {
    type Layer = DomainLayer;
}

impl ValueObject for FloorCount {}

impl FloorCount {
    pub fn count(&self) -> u32 {
        self.count
    }
}

impl From<f32> for FloorCount {
    fn from(figure: f32) -> Self {
        let floor = figure.floor().max(0.0);
        let count = floor as u32;
        Self { count }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_figure_loses_its_fraction_and_a_negative_figure_is_zero() {
        let figures = [2.9, 3.0, -1.5];

        let counts = figures.map(|figure| FloorCount::from(figure).count());

        assert_eq!(counts, [2, 3, 0]);
    }
}
