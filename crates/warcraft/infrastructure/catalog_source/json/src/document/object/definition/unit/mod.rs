pub mod combat;
pub mod editor;
pub mod hero;
pub mod kind;
pub mod mana_pool;
pub mod mode;
pub mod specialty;

use crate::document::default_value::DefaultValue;
use crate::document::identity::IdentityRecords;
use combat::CombatRecord;
use domain_driven_design_core::layer::{InfrastructureLayer, Layer};
use editor::presence::EditorPresenceRecord;
use editor::visibility::EditorVisibilityRecord;
use hero::HeroRecord;
use kind::UnitKindRecord;
use mode::UnitModeRecord;
use serde::{Deserialize, Serialize};
use specialty::UnitSpecialtyRecord;
use warcraft_core_unit::{
    EditorPresence, EditorVisibility, HeroAttributes, UnitBlueprint, UnitCombat, UnitDefinition,
    UnitKind, UnitMode, UnitSpecialty,
};

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Default, Deserialize, Serialize)]
#[serde(default, deny_unknown_fields)]
pub struct UnitRecord<'text> {
    #[serde(
        with = "UnitKindRecord",
        skip_serializing_if = "DefaultValue::is_default_value"
    )]
    pub kind: UnitKind,
    #[serde(skip_serializing_if = "DefaultValue::is_default_value")]
    pub construction_time: u32,
    #[serde(skip_serializing_if = "DefaultValue::is_default_value")]
    pub level: u32,
    #[serde(skip_serializing_if = "DefaultValue::is_default_value")]
    pub gold_cost: u32,
    #[serde(borrow, skip_serializing_if = "DefaultValue::is_default_value")]
    pub abilities: IdentityRecords<'text>,
    #[serde(borrow, skip_serializing_if = "DefaultValue::is_default_value")]
    pub hero_abilities: IdentityRecords<'text>,
    #[serde(borrow, skip_serializing_if = "DefaultValue::is_default_value")]
    pub researches: IdentityRecords<'text>,
    #[serde(borrow, skip_serializing_if = "DefaultValue::is_default_value")]
    pub structures: IdentityRecords<'text>,
    #[serde(borrow, skip_serializing_if = "DefaultValue::is_default_value")]
    pub trained_units: IdentityRecords<'text>,
    #[serde(borrow, skip_serializing_if = "DefaultValue::is_default_value")]
    pub sold_items: IdentityRecords<'text>,
    #[serde(borrow, skip_serializing_if = "DefaultValue::is_default_value")]
    pub sold_units: IdentityRecords<'text>,
    #[serde(
        with = "UnitModeRecord",
        skip_serializing_if = "DefaultValue::is_default_value"
    )]
    pub mode: UnitMode,
    #[serde(
        with = "EditorPresenceRecord",
        skip_serializing_if = "DefaultValue::is_default_value"
    )]
    pub editor_presence: EditorPresence,
    #[serde(
        with = "EditorVisibilityRecord",
        skip_serializing_if = "DefaultValue::is_default_value"
    )]
    pub editor_visibility: EditorVisibility,
    #[serde(
        with = "UnitSpecialtyRecord",
        skip_serializing_if = "DefaultValue::is_default_value"
    )]
    pub specialty: UnitSpecialty,
    #[serde(skip_serializing_if = "DefaultValue::is_default_value")]
    pub combat: CombatRecord,
    #[serde(skip_serializing_if = "DefaultValue::is_default_value")]
    pub hero_attributes: Option<HeroRecord>,
}

impl Layer for UnitRecord<'_> {
    type Layer = InfrastructureLayer;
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
        Self::from(UnitBlueprint {
            kind,
            construction_time,
            level,
            gold_cost,
            abilities: Vec::from(abilities),
            hero_abilities: Vec::from(hero_abilities),
            researches: Vec::from(researches),
            structures: Vec::from(structures),
            trained_units: Vec::from(trained_units),
            sold_items: Vec::from(sold_items),
            sold_units: Vec::from(sold_units),
            mode,
            editor_presence,
            editor_visibility,
            specialty,
            combat: UnitCombat::from(combat),
            hero_attributes: hero_attributes.map(HeroAttributes::from),
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use warcraft_core_identity::ObjectIdentity;

    #[test]
    fn a_unit_reads_from_its_text() {
        let text = r#"{"kind":"worker","construction_time":42,"level":2,"gold_cost":210,"abilities":["Aimp"],"hero_abilities":["AHbz"],"researches":["Rhme"],"structures":["htow"],"trained_units":["hpea"],"sold_items":["afac"],"sold_units":["ngsp"],"mode":"campaign","editor_presence":"absence","editor_visibility":"concealment","specialty":"specialty","combat":{"hit_points":300},"hero_attributes":{"primary_attribute":"strength"}}"#;

        let record: UnitRecord<'static> = serde_json::from_str(text).unwrap();

        let unit = UnitDefinition::from(record.clone());
        let combat = CombatRecord {
            hit_points: 300,
            ..CombatRecord::default()
        };
        let expectation = UnitDefinition::from(UnitBlueprint {
            kind: UnitKind::Worker,
            construction_time: 42,
            level: 2,
            gold_cost: 210,
            abilities: Vec::from(["Aimp"].map(ObjectIdentity::from)),
            hero_abilities: Vec::from(["AHbz"].map(ObjectIdentity::from)),
            researches: Vec::from(["Rhme"].map(ObjectIdentity::from)),
            structures: Vec::from(["htow"].map(ObjectIdentity::from)),
            trained_units: Vec::from(["hpea"].map(ObjectIdentity::from)),
            sold_items: Vec::from(["afac"].map(ObjectIdentity::from)),
            sold_units: Vec::from(["ngsp"].map(ObjectIdentity::from)),
            mode: UnitMode::Campaign,
            editor_presence: EditorPresence::Absence,
            editor_visibility: EditorVisibility::Concealment,
            specialty: UnitSpecialty::Specialty,
            combat: UnitCombat::from(combat),
            hero_attributes: Some(HeroAttributes::default()),
        });
        assert_eq!(unit, expectation);
        assert_eq!(serde_json::to_string(&record).unwrap(), text);
    }
}
