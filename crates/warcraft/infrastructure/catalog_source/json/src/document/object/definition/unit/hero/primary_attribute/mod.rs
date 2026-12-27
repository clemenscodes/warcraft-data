use domain_driven_design_core::layer::{InfrastructureLayer, Layer};
use serde::{Deserialize, Serialize};
use warcraft_core_unit::PrimaryAttribute;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Copy, Deserialize, Serialize)]
#[serde(remote = "PrimaryAttribute", rename_all = "snake_case")]
pub enum PrimaryAttributeRecord {
    Strength,
    Agility,
    Intelligence,
}

impl Layer for PrimaryAttributeRecord {
    type Layer = InfrastructureLayer;
}
