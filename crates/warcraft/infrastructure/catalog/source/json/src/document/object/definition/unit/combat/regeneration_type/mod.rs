use domain_driven_design_application::layer::{InfrastructureLayer, Layer};
use serde::{Deserialize, Serialize};
use warcraft_application::unit::RegenerationType;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Copy, Deserialize, Serialize)]
#[serde(remote = "RegenerationType", rename_all = "snake_case")]
pub enum RegenerationTypeDocument {
    AnyTime,
    Night,
    Blight,
    Absence,
}

impl Layer for RegenerationTypeDocument {
    type Layer = InfrastructureLayer;
}
