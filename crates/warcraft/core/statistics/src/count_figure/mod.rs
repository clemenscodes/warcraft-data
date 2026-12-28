use domain_driven_design_application::layer::{DomainLayer, Layer};

#[derive(Clone, Debug, PartialEq, PartialOrd, Copy, Default)]
pub struct CountFigure {
    figure: f32,
}

impl Layer for CountFigure {
    type Layer = DomainLayer;
}

impl CountFigure {
    pub fn figure(&self) -> f32 {
        self.figure
    }
}

impl From<u32> for CountFigure {
    fn from(count: u32) -> Self {
        let figure = count as f32;
        Self { figure }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_count_converts_into_the_same_figure() {
        let count = 425;

        let count_figure = CountFigure::from(count);

        assert_eq!(count_figure.figure(), 425.0);
    }
}
