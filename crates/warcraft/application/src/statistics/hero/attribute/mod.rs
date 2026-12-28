use crate::statistics::gain::Gain;
use domain_driven_design_application::layer::{ApplicationLayer, Layer};
use domain_driven_design_application::read_model::ReadModel;

#[derive(Clone, Debug, PartialEq, PartialOrd, Copy, Default)]
pub struct AttributeStatistic {
    attribute: warcraft_core_statistics::AttributeStatistic,
}

impl Layer for AttributeStatistic {
    type Layer = ApplicationLayer;
}

impl ReadModel for AttributeStatistic {}

impl AttributeStatistic {
    pub fn point_count(&self) -> u32 {
        self.attribute.point_count()
    }

    pub fn bonus_point_count(&self) -> u32 {
        self.attribute.bonus_point_count()
    }

    pub fn growth(&self) -> Gain {
        Gain::from(self.attribute.growth())
    }
}

impl From<warcraft_core_statistics::AttributeStatistic> for AttributeStatistic {
    fn from(attribute: warcraft_core_statistics::AttributeStatistic) -> Self {
        Self { attribute }
    }
}
