use domain_driven_design_core::layer::{InfrastructureLayer, Layer};
use serde::{Deserialize, Serialize};
use warcraft_core_combat::DefenseType;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Copy, Deserialize, Serialize)]
#[serde(remote = "DefenseType", rename_all = "snake_case")]
pub enum DefenseTypeRecord {
    LightArmor,
    MediumArmor,
    HeavyArmor,
    Fortification,
    NormalArmor,
    HeroArmor,
    DivineArmor,
    Absence,
}

impl Layer for DefenseTypeRecord {
    type Layer = InfrastructureLayer;
}
