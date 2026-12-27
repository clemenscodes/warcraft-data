use domain_driven_design_core::layer::{InfrastructureLayer, Layer};
use serde::{Deserialize, Serialize};
use warcraft_core_unit::UnitSpecialty;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Copy, Deserialize, Serialize)]
#[serde(remote = "UnitSpecialty", rename_all = "snake_case")]
pub enum UnitSpecialtyRecord {
    Specialty,
    Standard,
}

impl Layer for UnitSpecialtyRecord {
    type Layer = InfrastructureLayer;
}
