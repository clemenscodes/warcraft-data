use domain_driven_design_application::layer::{InfrastructureLayer, Layer};
use serde::{Deserialize, Serialize};
use warcraft_application::combat::DefenseType;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Copy, Deserialize, Serialize)]
#[serde(remote = "DefenseType", rename_all = "snake_case")]
pub enum DefenseTypeDocument {
    LightArmor,
    MediumArmor,
    HeavyArmor,
    Fortification,
    NormalArmor,
    HeroArmor,
    DivineArmor,
    Absence,
}

impl Layer for DefenseTypeDocument {
    type Layer = InfrastructureLayer;
}
