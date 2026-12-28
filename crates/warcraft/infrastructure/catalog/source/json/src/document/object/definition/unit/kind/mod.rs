use domain_driven_design_application::layer::{InfrastructureLayer, Layer};
use serde::{Deserialize, Serialize};
use warcraft_application::unit::UnitKind;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Copy, Deserialize, Serialize)]
#[serde(remote = "UnitKind", rename_all = "snake_case")]
pub enum UnitKindDocument {
    Soldier,
    Worker,
    Hero,
    Structure,
}

impl Layer for UnitKindDocument {
    type Layer = InfrastructureLayer;
}
