use domain_driven_design_core::layer::{InfrastructureLayer, Layer};
use serde::{Deserialize, Serialize};
use warcraft_core_unit::EditorPresence;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Copy, Deserialize, Serialize)]
#[serde(remote = "EditorPresence", rename_all = "snake_case")]
pub enum EditorPresenceRecord {
    Presence,
    Absence,
}

impl Layer for EditorPresenceRecord {
    type Layer = InfrastructureLayer;
}
