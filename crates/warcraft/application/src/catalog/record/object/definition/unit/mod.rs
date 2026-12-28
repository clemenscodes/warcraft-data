pub mod combat;
pub mod hero;
pub mod mana_pool;

use crate::unit::editor::{EditorPresence, EditorVisibility};
use crate::unit::{UnitKind, UnitMode, UnitSpecialty};
use combat::CombatRecord;
use domain_driven_design_application::layer::{ApplicationLayer, Layer};
use hero::HeroRecord;
use warcraft_core_identity::ObjectIdentity;
use warcraft_core_unit::{HeroAttributes, UnitBlueprint, UnitCombat, UnitDefinition};

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Default)]
pub struct UnitRecord<'text> {
    pub kind: UnitKind,
    pub construction_time: u32,
    pub level: u32,
    pub gold_cost: u32,
    pub abilities: Vec<&'text str>,
    pub hero_abilities: Vec<&'text str>,
    pub researches: Vec<&'text str>,
    pub structures: Vec<&'text str>,
    pub trained_units: Vec<&'text str>,
    pub sold_items: Vec<&'text str>,
    pub sold_units: Vec<&'text str>,
    pub mode: UnitMode,
    pub editor_presence: EditorPresence,
    pub editor_visibility: EditorVisibility,
    pub specialty: UnitSpecialty,
    pub combat: CombatRecord,
    pub hero_attributes: Option<HeroRecord>,
}

impl Layer for UnitRecord<'_> {
    type Layer = ApplicationLayer;
}

impl From<UnitRecord<'static>> for UnitDefinition {
    fn from(record: UnitRecord<'static>) -> Self {
        let UnitRecord {
            kind,
            construction_time,
            level,
            gold_cost,
            abilities,
            hero_abilities,
            researches,
            structures,
            trained_units,
            sold_items,
            sold_units,
            mode,
            editor_presence,
            editor_visibility,
            specialty,
            combat,
            hero_attributes,
        } = record;
        let resolve_identities = |texts: Vec<&'static str>| {
            let identities = texts.into_iter().map(ObjectIdentity::from);
            identities.collect()
        };
        Self::from(UnitBlueprint {
            kind: warcraft_core_unit::UnitKind::from(kind),
            construction_time,
            level,
            gold_cost,
            abilities: resolve_identities(abilities),
            hero_abilities: resolve_identities(hero_abilities),
            researches: resolve_identities(researches),
            structures: resolve_identities(structures),
            trained_units: resolve_identities(trained_units),
            sold_items: resolve_identities(sold_items),
            sold_units: resolve_identities(sold_units),
            mode: warcraft_core_unit::UnitMode::from(mode),
            editor_presence: warcraft_core_unit::EditorPresence::from(editor_presence),
            editor_visibility: warcraft_core_unit::EditorVisibility::from(editor_visibility),
            specialty: warcraft_core_unit::UnitSpecialty::from(specialty),
            combat: UnitCombat::from(combat),
            hero_attributes: hero_attributes.map(HeroAttributes::from),
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::catalog::record::object::definition::unit::combat::CombatRecord;
    use crate::catalog::record::object::definition::unit::hero::HeroRecord;

    #[test]
    fn the_record_of_a_unit_converts_into_its_counterpart_of_the_core() {
        let record = UnitRecord {
            kind: UnitKind::Worker,
            construction_time: 42,
            level: 2,
            gold_cost: 210,
            abilities: vec!["Aimp"],
            hero_abilities: vec!["AHbz"],
            researches: vec!["Rhme"],
            structures: vec!["htow"],
            trained_units: vec!["hpea"],
            sold_items: vec!["afac"],
            sold_units: vec!["ngsp"],
            mode: UnitMode::Campaign,
            editor_presence: EditorPresence::Absence,
            editor_visibility: EditorVisibility::Concealment,
            specialty: UnitSpecialty::Specialty,
            combat: CombatRecord {
                hit_points: 300,
                ..CombatRecord::default()
            },
            hero_attributes: Some(HeroRecord::default()),
        };

        let counterpart = UnitDefinition::from(record);

        let expectation = UnitDefinition::from(UnitBlueprint {
            kind: warcraft_core_unit::UnitKind::Worker,
            construction_time: 42,
            level: 2,
            gold_cost: 210,
            abilities: vec![ObjectIdentity::from("Aimp")],
            hero_abilities: vec![ObjectIdentity::from("AHbz")],
            researches: vec![ObjectIdentity::from("Rhme")],
            structures: vec![ObjectIdentity::from("htow")],
            trained_units: vec![ObjectIdentity::from("hpea")],
            sold_items: vec![ObjectIdentity::from("afac")],
            sold_units: vec![ObjectIdentity::from("ngsp")],
            mode: warcraft_core_unit::UnitMode::Campaign,
            editor_presence: warcraft_core_unit::EditorPresence::Absence,
            editor_visibility: warcraft_core_unit::EditorVisibility::Concealment,
            specialty: warcraft_core_unit::UnitSpecialty::Specialty,
            combat: UnitCombat::from(CombatRecord {
                hit_points: 300,
                ..CombatRecord::default()
            }),
            hero_attributes: Some(HeroAttributes::default()),
        });
        assert_eq!(counterpart, expectation);
    }
}
