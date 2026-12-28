use crate::identity::ObjectIdentity;
use crate::statistics::UnitStatistics;
use crate::unit::statistics::error::UnitStatisticsError;
use domain_driven_design_application::layer::{ApplicationLayer, Layer};
use domain_driven_design_application::query::Query;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Copy, Default)]
pub struct UnitStatisticsQuery {
    unit: ObjectIdentity,
    hero_level: u32,
}

impl Layer for UnitStatisticsQuery {
    type Layer = ApplicationLayer;
}

impl Query for UnitStatisticsQuery {
    type Output = Result<UnitStatistics, UnitStatisticsError>;
}

impl From<(ObjectIdentity, u32)> for UnitStatisticsQuery {
    fn from((unit, hero_level): (ObjectIdentity, u32)) -> Self {
        Self { unit, hero_level }
    }
}

impl UnitStatisticsQuery {
    pub(crate) fn unit(&self) -> ObjectIdentity {
        self.unit
    }

    pub(crate) fn hero_level(&self) -> u32 {
        self.hero_level
    }
}
