use domain_driven_design_application::layer::{InfrastructureLayer, Layer};
use serde::{Deserialize, Serialize};
use warcraft_application::unit::UnitSpecialty;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Copy, Deserialize, Serialize)]
#[serde(remote = "UnitSpecialty", rename_all = "snake_case")]
pub enum UnitSpecialtyDocument {
    Specialty,
    Standard,
}

impl Layer for UnitSpecialtyDocument {
    type Layer = InfrastructureLayer;
}
