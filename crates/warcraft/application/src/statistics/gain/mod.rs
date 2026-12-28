use domain_driven_design_application::layer::{ApplicationLayer, Layer};
use domain_driven_design_application::read_model::ReadModel;

#[derive(Clone, Debug, PartialEq, PartialOrd, Copy, Default)]
pub struct Gain {
    gain: warcraft_core_statistics::Gain,
}

impl Layer for Gain {
    type Layer = ApplicationLayer;
}

impl ReadModel for Gain {}

impl Gain {
    pub fn figure(&self) -> f32 {
        self.gain.figure()
    }

    pub fn is_zero(&self) -> bool {
        self.gain.is_zero()
    }
}

impl From<f32> for Gain {
    fn from(figure: f32) -> Self {
        let gain = warcraft_core_statistics::Gain::from(figure);
        Self { gain }
    }
}

impl From<warcraft_core_statistics::Gain> for Gain {
    fn from(gain: warcraft_core_statistics::Gain) -> Self {
        Self { gain }
    }
}
