use domain_driven_design_application::layer::{ApplicationLayer, Layer};
use domain_driven_design_application::read_model::ReadModel;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Copy, Default)]
pub struct Mana {
    mana: warcraft_core_statistics::Mana,
}

impl Layer for Mana {
    type Layer = ApplicationLayer;
}

impl ReadModel for Mana {}

impl Mana {
    pub fn point_count(&self) -> u32 {
        self.mana.point_count()
    }

    pub fn is_zero(&self) -> bool {
        self.mana.is_zero()
    }
}

impl From<u32> for Mana {
    fn from(point_count: u32) -> Self {
        let mana = warcraft_core_statistics::Mana::from(point_count);
        Self { mana }
    }
}

impl From<warcraft_core_statistics::Mana> for Mana {
    fn from(mana: warcraft_core_statistics::Mana) -> Self {
        Self { mana }
    }
}
