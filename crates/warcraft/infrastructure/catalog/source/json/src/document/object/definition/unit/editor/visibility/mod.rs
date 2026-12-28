use domain_driven_design_application::layer::{InfrastructureLayer, Layer};
use serde::{Deserialize, Serialize};
use warcraft_application::unit::editor::EditorVisibility;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Copy, Deserialize, Serialize)]
#[serde(remote = "EditorVisibility", rename_all = "snake_case")]
pub enum EditorVisibilityDocument {
    Visibility,
    Concealment,
}

impl Layer for EditorVisibilityDocument {
    type Layer = InfrastructureLayer;
}
