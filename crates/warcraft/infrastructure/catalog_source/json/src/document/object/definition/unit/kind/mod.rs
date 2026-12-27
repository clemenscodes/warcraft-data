use domain_driven_design_core::layer::{InfrastructureLayer, Layer};
use serde::{Deserialize, Serialize};
use warcraft_core_unit::UnitKind;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Copy, Deserialize, Serialize)]
#[serde(remote = "UnitKind", rename_all = "snake_case")]
pub enum UnitKindRecord {
    Soldier,
    Worker,
    Hero,
    Structure,
}

impl Layer for UnitKindRecord {
    type Layer = InfrastructureLayer;
}
