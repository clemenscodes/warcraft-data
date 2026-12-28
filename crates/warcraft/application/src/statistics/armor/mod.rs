use domain_driven_design_application::layer::{ApplicationLayer, Layer};
use domain_driven_design_application::read_model::ReadModel;

#[derive(Clone, Debug, PartialEq, PartialOrd, Copy, Default)]
pub struct ArmorFigure {
    armor: warcraft_core_statistics::ArmorFigure,
}

impl Layer for ArmorFigure {
    type Layer = ApplicationLayer;
}

impl ReadModel for ArmorFigure {}

impl ArmorFigure {
    pub fn figure(&self) -> f32 {
        self.armor.figure()
    }

    pub fn resolve_survival_factor(&self) -> f32 {
        self.armor.resolve_survival_factor()
    }
}

impl From<f32> for ArmorFigure {
    fn from(figure: f32) -> Self {
        let armor = warcraft_core_statistics::ArmorFigure::from(figure);
        Self { armor }
    }
}

impl From<warcraft_core_statistics::ArmorFigure> for ArmorFigure {
    fn from(armor: warcraft_core_statistics::ArmorFigure) -> Self {
        Self { armor }
    }
}
