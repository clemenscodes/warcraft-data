use domain_driven_design_application::layer::{DomainLayer, Layer};

#[derive(Clone, Debug, PartialEq, PartialOrd, Copy, Default)]
pub struct AttackSpeed {
    cooldown: f32,
}

impl Layer for AttackSpeed {
    type Layer = DomainLayer;
}

impl AttackSpeed {
    pub fn cooldown(&self) -> f32 {
        self.cooldown
    }
}

impl From<f32> for AttackSpeed {
    fn from(cooldown: f32) -> Self {
        Self { cooldown }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_speed_yields_its_cooldown() {
        let cooldown = 1.35;

        let attack_speed = AttackSpeed::from(cooldown);

        assert_eq!(attack_speed.cooldown(), 1.35);
    }
}
