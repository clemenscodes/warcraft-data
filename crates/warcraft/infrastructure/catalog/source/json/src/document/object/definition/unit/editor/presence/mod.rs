use domain_driven_design_application::layer::{InfrastructureLayer, Layer};
use serde::{Deserialize, Serialize};
use warcraft_application::unit::editor::EditorPresence;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Copy, Deserialize, Serialize)]
#[serde(remote = "EditorPresence", rename_all = "snake_case")]
pub enum EditorPresenceDocument {
    Presence,
    Absence,
}

impl Layer for EditorPresenceDocument {
    type Layer = InfrastructureLayer;
}
