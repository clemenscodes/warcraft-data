pub mod class;
pub mod off_state;

use crate::document::coordinate::CoordinateRecord;
use crate::document::default_value::DefaultValue;
use class::AbilityClassRecord;
use domain_driven_design_core::layer::{InfrastructureLayer, Layer};
use off_state::OffStateRecord;
use serde::{Deserialize, Serialize};
use warcraft_core_ability::{
    AbilityBlueprint, AbilityClass, AbilityDefinition, MAXIMUM_ABILITY_LEVEL, OffState,
};
use warcraft_core_grid::Coordinate;
use warcraft_core_identity::ObjectIdentity;
use warcraft_core_quantity::{Chance, Cooldown};

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Default, Deserialize, Serialize)]
#[serde(default, deny_unknown_fields)]
pub struct AbilityRecord<'text> {
    #[serde(skip_serializing_if = "DefaultValue::is_default_value")]
    pub maximum_level: usize,
    #[serde(
        with = "AbilityClassRecord",
        skip_serializing_if = "DefaultValue::is_default_value"
    )]
    pub class: AbilityClass,
    #[serde(skip_serializing_if = "DefaultValue::is_default_value")]
    pub cooldowns: [u32; MAXIMUM_ABILITY_LEVEL],
    #[serde(skip_serializing_if = "DefaultValue::is_default_value")]
    pub evasion_chances: [u16; MAXIMUM_ABILITY_LEVEL],
    #[serde(skip_serializing_if = "DefaultValue::is_default_value")]
    pub default_button_position: Option<CoordinateRecord>,
    #[serde(skip_serializing_if = "DefaultValue::is_default_value")]
    pub default_research_button_position: Option<CoordinateRecord>,
    #[serde(skip_serializing_if = "DefaultValue::is_default_value")]
    pub ubertip: Option<String>,
    #[serde(skip_serializing_if = "DefaultValue::is_default_value")]
    pub research_ubertip: Option<String>,
    #[serde(borrow, skip_serializing_if = "DefaultValue::is_default_value")]
    pub code: Option<&'text str>,
    #[serde(borrow, skip_serializing_if = "DefaultValue::is_default_value")]
    pub morph_unit: Option<&'text str>,
    #[serde(skip_serializing_if = "DefaultValue::is_default_value")]
    pub off_state: OffStateRecord,
}

impl Layer for AbilityRecord<'_> {
    type Layer = InfrastructureLayer;
}

impl From<AbilityRecord<'static>> for AbilityDefinition {
    fn from(record: AbilityRecord<'static>) -> Self {
        let AbilityRecord {
            maximum_level,
            class,
            cooldowns,
            evasion_chances,
            default_button_position,
            default_research_button_position,
            ubertip,
            research_ubertip,
            code,
            morph_unit,
            off_state,
        } = record;
        Self::from(AbilityBlueprint {
            maximum_level,
            class,
            cooldowns: cooldowns.map(Cooldown::from),
            evasion_chances: evasion_chances.map(Chance::from),
            default_button_position: default_button_position.map(Coordinate::from),
            default_research_button_position: default_research_button_position
                .map(Coordinate::from),
            ubertip,
            research_ubertip,
            code: code.map(ObjectIdentity::from),
            morph_unit: morph_unit.map(ObjectIdentity::from),
            off_state: OffState::from(off_state),
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_ability_reads_from_its_text() {
        let text = r#"{"maximum_level":3,"class":"ultimate","cooldowns":[9000,8000,7000,0,0],"evasion_chances":[100,200,300,0,0],"default_button_position":"0,2","default_research_button_position":"1,0","ubertip":"Burns.","research_ubertip":"Burns more.","code":"AHfs","morph_unit":"hfoo","off_state":{"tip":"Stop"}}"#;

        let record: AbilityRecord<'static> = serde_json::from_str(text).unwrap();

        let ability = AbilityDefinition::from(record.clone());
        let off_state = OffState::from(OffStateRecord {
            tip: Some(String::from("Stop")),
            ..OffStateRecord::default()
        });
        let expectation = AbilityDefinition::from(AbilityBlueprint {
            maximum_level: 3,
            class: AbilityClass::Ultimate,
            cooldowns: [9000, 8000, 7000, 0, 0].map(Cooldown::from),
            evasion_chances: [100, 200, 300, 0, 0].map(Chance::from),
            default_button_position: "0,2".parse().ok(),
            default_research_button_position: "1,0".parse().ok(),
            ubertip: Some(String::from("Burns.")),
            research_ubertip: Some(String::from("Burns more.")),
            code: Some(ObjectIdentity::from("AHfs")),
            morph_unit: Some(ObjectIdentity::from("hfoo")),
            off_state,
        });
        assert_eq!(ability, expectation);
        assert_eq!(serde_json::to_string(&record).unwrap(), text);
    }
}
