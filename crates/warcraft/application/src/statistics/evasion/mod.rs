use domain_driven_design_application::layer::{ApplicationLayer, Layer};
use domain_driven_design_application::read_model::ReadModel;

#[derive(Clone, Debug, PartialEq, PartialOrd, Copy, Default)]
pub struct Evasion {
    evasion: warcraft_core_statistics::Evasion,
}

impl Layer for Evasion {
    type Layer = ApplicationLayer;
}

impl ReadModel for Evasion {}

impl Evasion {
    pub fn chance(&self) -> f32 {
        self.evasion.chance()
    }

    pub fn percent(&self) -> f32 {
        self.evasion.percent()
    }

    pub fn is_zero(&self) -> bool {
        self.evasion.is_zero()
    }

    pub fn resolve_survival_factor(&self) -> f32 {
        self.evasion.resolve_survival_factor()
    }
}

impl From<f32> for Evasion {
    fn from(chance: f32) -> Self {
        let evasion = warcraft_core_statistics::Evasion::from(chance);
        Self { evasion }
    }
}

impl From<warcraft_core_statistics::Evasion> for Evasion {
    fn from(evasion: warcraft_core_statistics::Evasion) -> Self {
        Self { evasion }
    }
}

impl From<Evasion> for warcraft_core_statistics::Evasion {
    fn from(evasion_figure: Evasion) -> Self {
        evasion_figure.evasion
    }
}
