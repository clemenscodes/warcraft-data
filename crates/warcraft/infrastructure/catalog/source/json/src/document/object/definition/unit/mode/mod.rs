use domain_driven_design_application::layer::{InfrastructureLayer, Layer};
use serde::{Deserialize, Serialize};
use warcraft_application::unit::UnitMode;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Copy, Deserialize, Serialize)]
#[serde(remote = "UnitMode", rename_all = "snake_case")]
pub enum UnitModeDocument {
    Melee,
    Campaign,
}

impl Layer for UnitModeDocument {
    type Layer = InfrastructureLayer;
}
