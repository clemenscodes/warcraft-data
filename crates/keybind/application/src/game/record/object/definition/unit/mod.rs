mod kind;

use crate::identity::ObjectIdentity;
use domain_driven_design_application::layer::{ApplicationLayer, Layer};
use keybind_core_unit::{UnitBlueprint, UnitDefinition};
pub use kind::UnitKind;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Default)]
pub struct UnitRecord {
    pub kind: UnitKind,
    pub abilities: Vec<ObjectIdentity>,
    pub hero_abilities: Vec<ObjectIdentity>,
    pub researches: Vec<ObjectIdentity>,
    pub structures: Vec<ObjectIdentity>,
    pub trained_units: Vec<ObjectIdentity>,
    pub sold_items: Vec<ObjectIdentity>,
    pub sold_units: Vec<ObjectIdentity>,
    pub commands: Vec<ObjectIdentity>,
}

impl Layer for UnitRecord {
    type Layer = ApplicationLayer;
}

impl From<UnitRecord> for UnitDefinition {
    fn from(unit_record: UnitRecord) -> Self {
        let UnitRecord {
            kind,
            abilities,
            hero_abilities,
            researches,
            structures,
            trained_units,
            sold_items,
            sold_units,
            commands,
        } = unit_record;
        let resolve_identities = |identities: Vec<ObjectIdentity>| {
            let core_identities = identities
                .into_iter()
                .map(keybind_core_identity::ObjectIdentity::from);
            core_identities.collect()
        };
        Self::from(UnitBlueprint {
            kind: keybind_core_unit::UnitKind::from(kind),
            abilities: resolve_identities(abilities),
            hero_abilities: resolve_identities(hero_abilities),
            researches: resolve_identities(researches),
            structures: resolve_identities(structures),
            trained_units: resolve_identities(trained_units),
            sold_items: resolve_identities(sold_items),
            sold_units: resolve_identities(sold_units),
            commands: resolve_identities(commands),
        })
    }
}
