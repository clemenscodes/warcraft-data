use domain_driven_design_core::layer::{InfrastructureLayer, Layer};
use serde::{Deserialize, Serialize};
use warcraft_core_unit::RegenerationType;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Copy, Deserialize, Serialize)]
#[serde(remote = "RegenerationType", rename_all = "snake_case")]
pub enum RegenerationTypeRecord {
    AnyTime,
    Night,
    Blight,
    Absence,
}

impl Layer for RegenerationTypeRecord {
    type Layer = InfrastructureLayer;
}
