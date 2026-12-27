use domain_driven_design_core::layer::{InfrastructureLayer, Layer};
use serde::{Deserialize, Serialize};
use warcraft_core_combat::AttackType;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Copy, Deserialize, Serialize)]
#[serde(remote = "AttackType", rename_all = "snake_case")]
pub enum AttackTypeRecord {
    NormalAttack,
    PierceAttack,
    SiegeAttack,
    MagicAttack,
    ChaosAttack,
    HeroAttack,
    SpellAttack,
    UnknownType,
}

impl Layer for AttackTypeRecord {
    type Layer = InfrastructureLayer;
}
