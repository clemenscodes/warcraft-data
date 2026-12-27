use domain_driven_design_core::layer::{InfrastructureLayer, Layer};
use serde::{Deserialize, Serialize};
use warcraft_core_ability::AbilityClass;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Copy, Deserialize, Serialize)]
#[serde(remote = "AbilityClass", rename_all = "snake_case")]
pub enum AbilityClassRecord {
    Standard,
    Ultimate,
}

impl Layer for AbilityClassRecord {
    type Layer = InfrastructureLayer;
}
