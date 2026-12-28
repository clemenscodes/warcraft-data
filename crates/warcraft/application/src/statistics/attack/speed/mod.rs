use domain_driven_design_application::layer::{ApplicationLayer, Layer};
use domain_driven_design_application::read_model::ReadModel;

#[derive(Clone, Debug, PartialEq, PartialOrd, Copy, Default)]
pub struct AttackSpeed {
    speed: warcraft_core_statistics::AttackSpeed,
}

impl Layer for AttackSpeed {
    type Layer = ApplicationLayer;
}

impl ReadModel for AttackSpeed {}

impl AttackSpeed {
    pub fn cooldown(&self) -> f32 {
        self.speed.cooldown()
    }
}

impl From<f32> for AttackSpeed {
    fn from(cooldown: f32) -> Self {
        let speed = warcraft_core_statistics::AttackSpeed::from(cooldown);
        Self { speed }
    }
}

impl From<warcraft_core_statistics::AttackSpeed> for AttackSpeed {
    fn from(speed: warcraft_core_statistics::AttackSpeed) -> Self {
        Self { speed }
    }
}
