use domain_driven_design_application::layer::{ApplicationLayer, Layer};
use domain_driven_design_application::read_model::ReadModel;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Copy, Default)]
pub struct Cooldown {
    cooldown: warcraft_core_quantity::Cooldown,
}

impl Layer for Cooldown {
    type Layer = ApplicationLayer;
}

impl ReadModel for Cooldown {}

impl Cooldown {
    pub fn millisecond_count(&self) -> u32 {
        self.cooldown.millisecond_count()
    }
}

impl From<u32> for Cooldown {
    fn from(millisecond_count: u32) -> Self {
        let cooldown = warcraft_core_quantity::Cooldown::from(millisecond_count);
        Self { cooldown }
    }
}

impl From<warcraft_core_quantity::Cooldown> for Cooldown {
    fn from(cooldown: warcraft_core_quantity::Cooldown) -> Self {
        Self { cooldown }
    }
}

impl From<Cooldown> for f32 {
    fn from(cooldown: Cooldown) -> Self {
        Self::from(cooldown.cooldown)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_cooldown_reads_in_milliseconds_and_in_seconds() {
        let cooldown = Cooldown::from(1500);

        let figure = f32::from(cooldown);

        assert_eq!(cooldown.millisecond_count(), 1500);
        assert_eq!(figure, 1.5);
    }
}
