use domain_driven_design_application::layer::{InfrastructureLayer, Layer};
use serde::{Deserialize, Serialize};
use warcraft_application::combat::WeaponType;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Copy, Deserialize, Serialize)]
#[serde(remote = "WeaponType", rename_all = "snake_case")]
pub enum WeaponTypeDocument {
    NormalWeapon,
    InstantWeapon,
    Artillery,
    ArtilleryLine,
    Missile,
    MissileSplash,
    MissileBounce,
    MissileLine,
    Absence,
    UnknownType,
}

impl Layer for WeaponTypeDocument {
    type Layer = InfrastructureLayer;
}
