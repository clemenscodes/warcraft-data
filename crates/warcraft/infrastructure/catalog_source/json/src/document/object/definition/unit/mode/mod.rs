use domain_driven_design_core::layer::{InfrastructureLayer, Layer};
use serde::{Deserialize, Serialize};
use warcraft_core_unit::UnitMode;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Copy, Deserialize, Serialize)]
#[serde(remote = "UnitMode", rename_all = "snake_case")]
pub enum UnitModeRecord {
    Melee,
    Campaign,
}

impl Layer for UnitModeRecord {
    type Layer = InfrastructureLayer;
}
