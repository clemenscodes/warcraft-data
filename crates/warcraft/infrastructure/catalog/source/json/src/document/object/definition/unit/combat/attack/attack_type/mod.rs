use domain_driven_design_application::layer::{InfrastructureLayer, Layer};
use serde::{Deserialize, Serialize};
use warcraft_application::combat::AttackType;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Copy, Deserialize, Serialize)]
#[serde(remote = "AttackType", rename_all = "snake_case")]
pub enum AttackTypeDocument {
    NormalAttack,
    PierceAttack,
    SiegeAttack,
    MagicAttack,
    ChaosAttack,
    HeroAttack,
    SpellAttack,
    UnknownType,
}

impl Layer for AttackTypeDocument {
    type Layer = InfrastructureLayer;
}
