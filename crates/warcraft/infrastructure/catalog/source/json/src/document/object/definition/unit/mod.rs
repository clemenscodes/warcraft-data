pub mod combat;
pub mod editor;
pub mod hero;
pub mod kind;
pub mod mana_pool;
pub mod mode;
pub mod specialty;

use crate::document::default_value::DefaultValue;
use crate::document::identity::IdentityDocuments;
use combat::CombatDocument;
use domain_driven_design_application::layer::{InfrastructureLayer, Layer};
use editor::presence::EditorPresenceDocument;
use editor::visibility::EditorVisibilityDocument;
use hero::HeroDocument;
use kind::UnitKindDocument;
use mode::UnitModeDocument;
use serde::{Deserialize, Serialize};
use specialty::UnitSpecialtyDocument;
use warcraft_application::catalog::record::object::definition::unit::UnitRecord;
use warcraft_application::catalog::record::object::definition::unit::combat::CombatRecord;
use warcraft_application::catalog::record::object::definition::unit::hero::HeroRecord;
use warcraft_application::unit::editor::{EditorPresence, EditorVisibility};
use warcraft_application::unit::{UnitKind, UnitMode, UnitSpecialty};

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Default, Deserialize, Serialize)]
#[serde(default, deny_unknown_fields)]
pub struct UnitDocument<'text> {
    #[serde(
        with = "UnitKindDocument",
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
    pub abilities: IdentityDocuments<'text>,
    #[serde(borrow, skip_serializing_if = "DefaultValue::is_default_value")]
    pub hero_abilities: IdentityDocuments<'text>,
    #[serde(borrow, skip_serializing_if = "DefaultValue::is_default_value")]
    pub researches: IdentityDocuments<'text>,
    #[serde(borrow, skip_serializing_if = "DefaultValue::is_default_value")]
    pub structures: IdentityDocuments<'text>,
    #[serde(borrow, skip_serializing_if = "DefaultValue::is_default_value")]
    pub trained_units: IdentityDocuments<'text>,
    #[serde(borrow, skip_serializing_if = "DefaultValue::is_default_value")]
    pub sold_items: IdentityDocuments<'text>,
    #[serde(borrow, skip_serializing_if = "DefaultValue::is_default_value")]
    pub sold_units: IdentityDocuments<'text>,
    #[serde(
        with = "UnitModeDocument",
        skip_serializing_if = "DefaultValue::is_default_value"
    )]
    pub mode: UnitMode,
    #[serde(
        with = "EditorPresenceDocument",
        skip_serializing_if = "DefaultValue::is_default_value"
    )]
    pub editor_presence: EditorPresence,
    #[serde(
        with = "EditorVisibilityDocument",
        skip_serializing_if = "DefaultValue::is_default_value"
    )]
    pub editor_visibility: EditorVisibility,
    #[serde(
        with = "UnitSpecialtyDocument",
        skip_serializing_if = "DefaultValue::is_default_value"
    )]
    pub specialty: UnitSpecialty,
    #[serde(skip_serializing_if = "DefaultValue::is_default_value")]
    pub combat: CombatDocument,
    #[serde(skip_serializing_if = "DefaultValue::is_default_value")]
    pub hero_attributes: Option<HeroDocument>,
}

impl Layer for UnitDocument<'_> {
    type Layer = InfrastructureLayer;
}

impl<'text> From<UnitRecord<'text>> for UnitDocument<'text> {
    fn from(record: UnitRecord<'text>) -> Self {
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
        Self {
            kind,
            construction_time,
            level,
            gold_cost,
            abilities: IdentityDocuments::from(abilities),
            hero_abilities: IdentityDocuments::from(hero_abilities),
            researches: IdentityDocuments::from(researches),
            structures: IdentityDocuments::from(structures),
            trained_units: IdentityDocuments::from(trained_units),
            sold_items: IdentityDocuments::from(sold_items),
            sold_units: IdentityDocuments::from(sold_units),
            mode,
            editor_presence,
            editor_visibility,
            specialty,
            combat: CombatDocument::from(combat),
            hero_attributes: hero_attributes.map(HeroDocument::from),
        }
    }
}

impl<'text> From<UnitDocument<'text>> for UnitRecord<'text> {
    fn from(document: UnitDocument<'text>) -> Self {
        let UnitDocument {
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
        } = document;
        Self {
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
            combat: CombatRecord::from(combat),
            hero_attributes: hero_attributes.map(HeroRecord::from),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const DOCUMENT_TEXT: &str = r#"{"kind":"worker","construction_time":42,"level":2,"gold_cost":210,"abilities":["Aimp"],"hero_abilities":["AHbz"],"researches":["Rhme"],"structures":["htow"],"trained_units":["hpea"],"sold_items":["afac"],"sold_units":["ngsp"],"mode":"campaign","editor_presence":"absence","editor_visibility":"concealment","specialty":"specialty","combat":{"hit_points":300},"hero_attributes":{"primary_attribute":"strength"}}"#;

    mod fixture {
        use super::*;

        pub(super) fn record_factory() -> UnitRecord<'static> {
            UnitRecord {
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
            }
        }
    }

    #[test]
    fn a_unit_reads_from_its_text() {
        let record = fixture::record_factory();

        let document: UnitDocument<'static> = serde_json::from_str(DOCUMENT_TEXT).unwrap();

        assert_eq!(UnitRecord::from(document), record);
    }

    #[test]
    fn a_unit_serializes_as_its_text() {
        let record = fixture::record_factory();

        let document = UnitDocument::from(record);

        let text = serde_json::to_string(&document).unwrap();
        assert_eq!(text, DOCUMENT_TEXT);
    }
}
