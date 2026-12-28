mod falloff;

use domain_driven_design_application::layer::{DomainLayer, Layer};
use falloff::ArmorFalloff;

const ARMOR_STEP: f32 = 0.06;

#[derive(Clone, Debug, PartialEq, PartialOrd, Copy, Default)]
pub struct ArmorFigure {
    figure: f32,
}

impl Layer for ArmorFigure {
    type Layer = DomainLayer;
}

impl ArmorFigure {
    pub fn figure(&self) -> f32 {
        self.figure
    }

    pub fn resolve_survival_factor(&self) -> f32 {
        if self.figure >= 0.0 {
            1.0 + ARMOR_STEP * self.figure
        } else {
            let damage_factor = 2.0 - ArmorFalloff::from(-self.figure).factor();
            1.0 / damage_factor
        }
    }
}

impl From<f32> for ArmorFigure {
    fn from(figure: f32) -> Self {
        Self { figure }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_armor_yields_its_figure() {
        let figure = 2.5;

        let armor_figure = ArmorFigure::from(figure);

        assert_eq!(armor_figure.figure(), 2.5);
    }

    #[test]
    fn an_armor_strengthens_a_unit_and_a_negative_armor_weakens_it() {
        let armor_figures = [3.0, 0.0, -1.0].map(ArmorFigure::from);

        let armor_factors = armor_figures
            .map(|armor_figure| armor_figure.resolve_survival_factor());

        assert_eq!(armor_factors, [1.0 + 0.06 * 3.0, 1.0, 1.0 / (2.0 - 0.94)]);
    }
}
