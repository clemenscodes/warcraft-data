use domain_driven_design_application::layer::{InfrastructureLayer, Layer};
use serde::{Deserialize, Serialize};
use warcraft_application::ability::AbilityClass;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Copy, Deserialize, Serialize)]
#[serde(remote = "AbilityClass", rename_all = "snake_case")]
pub enum AbilityClassDocument {
    Standard,
    Ultimate,
}

impl Layer for AbilityClassDocument {
    type Layer = InfrastructureLayer;
}
