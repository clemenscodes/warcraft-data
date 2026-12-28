use domain_driven_design_application::layer::{InfrastructureLayer, Layer};
use serde::{Deserialize, Serialize};
use warcraft_application::unit::PrimaryAttribute;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Copy, Deserialize, Serialize)]
#[serde(remote = "PrimaryAttribute", rename_all = "snake_case")]
pub enum PrimaryAttributeDocument {
    Strength,
    Agility,
    Intelligence,
}

impl Layer for PrimaryAttributeDocument {
    type Layer = InfrastructureLayer;
}
