use domain_driven_design_core::layer::{InfrastructureLayer, Layer};
use serde::{Deserialize, Serialize};
use warcraft_core_unit::EditorVisibility;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Copy, Deserialize, Serialize)]
#[serde(remote = "EditorVisibility", rename_all = "snake_case")]
pub enum EditorVisibilityRecord {
    Visibility,
    Concealment,
}

impl Layer for EditorVisibilityRecord {
    type Layer = InfrastructureLayer;
}
