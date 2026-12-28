pub mod class;
pub mod off_state;

use crate::document::coordinate::CoordinateDocument;
use crate::document::default_value::DefaultValue;
use class::AbilityClassDocument;
use domain_driven_design_application::layer::{InfrastructureLayer, Layer};
use off_state::OffStateDocument;
use serde::{Deserialize, Serialize};
use warcraft_application::ability::{AbilityClass, MAXIMUM_ABILITY_LEVEL};
use warcraft_application::catalog::record::object::definition::ability::AbilityRecord;
use warcraft_application::catalog::record::object::definition::ability::off_state::OffStateRecord;
use warcraft_application::grid::Coordinate;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Default, Deserialize, Serialize)]
#[serde(default, deny_unknown_fields)]
pub struct AbilityDocument<'text> {
    #[serde(skip_serializing_if = "DefaultValue::is_default_value")]
    pub maximum_level: usize,
    #[serde(
        with = "AbilityClassDocument",
        skip_serializing_if = "DefaultValue::is_default_value"
    )]
    pub class: AbilityClass,
    #[serde(skip_serializing_if = "DefaultValue::is_default_value")]
    pub cooldowns: [u32; MAXIMUM_ABILITY_LEVEL],
    #[serde(skip_serializing_if = "DefaultValue::is_default_value")]
    pub evasion_chances: [u16; MAXIMUM_ABILITY_LEVEL],
    #[serde(skip_serializing_if = "DefaultValue::is_default_value")]
    pub default_button_position: Option<CoordinateDocument>,
    #[serde(skip_serializing_if = "DefaultValue::is_default_value")]
    pub default_research_button_position: Option<CoordinateDocument>,
    #[serde(skip_serializing_if = "DefaultValue::is_default_value")]
    pub ubertip: Option<String>,
    #[serde(skip_serializing_if = "DefaultValue::is_default_value")]
    pub research_ubertip: Option<String>,
    #[serde(borrow, skip_serializing_if = "DefaultValue::is_default_value")]
    pub code: Option<&'text str>,
    #[serde(borrow, skip_serializing_if = "DefaultValue::is_default_value")]
    pub morph_unit: Option<&'text str>,
    #[serde(skip_serializing_if = "DefaultValue::is_default_value")]
    pub off_state: OffStateDocument,
}

impl Layer for AbilityDocument<'_> {
    type Layer = InfrastructureLayer;
}

impl<'text> From<AbilityRecord<'text>> for AbilityDocument<'text> {
    fn from(record: AbilityRecord<'text>) -> Self {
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
        Self {
            maximum_level,
            class,
            cooldowns,
            evasion_chances,
            default_button_position: default_button_position.map(CoordinateDocument::from),
            default_research_button_position: default_research_button_position
                .map(CoordinateDocument::from),
            ubertip,
            research_ubertip,
            code,
            morph_unit,
            off_state: OffStateDocument::from(off_state),
        }
    }
}

impl<'text> From<AbilityDocument<'text>> for AbilityRecord<'text> {
    fn from(document: AbilityDocument<'text>) -> Self {
        let AbilityDocument {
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
        } = document;
        Self {
            maximum_level,
            class,
            cooldowns,
            evasion_chances,
            default_button_position: default_button_position.map(Coordinate::from),
            default_research_button_position: default_research_button_position
                .map(Coordinate::from),
            ubertip,
            research_ubertip,
            code,
            morph_unit,
            off_state: OffStateRecord::from(off_state),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use warcraft_application::grid::{Column, Row};

    const DOCUMENT_TEXT: &str = r#"{"maximum_level":3,"class":"ultimate","cooldowns":[9000,8000,7000,0,0],"evasion_chances":[100,200,300,0,0],"default_button_position":"0,2","default_research_button_position":"1,0","ubertip":"Burns.","research_ubertip":"Burns more.","code":"AHfs","morph_unit":"hfoo","off_state":{"tip":"Stop"}}"#;

    mod fixture {
        use super::*;

        pub(super) fn record_factory() -> AbilityRecord<'static> {
            AbilityRecord {
                maximum_level: 3,
                class: AbilityClass::Ultimate,
                cooldowns: [9000, 8000, 7000, 0, 0],
                evasion_chances: [100, 200, 300, 0, 0],
                default_button_position: Some(Coordinate::from((Column::LeftEdge, Row::Bottom))),
                default_research_button_position: Some(Coordinate::from((
                    Column::LeftCenter,
                    Row::Top,
                ))),
                ubertip: Some(String::from("Burns.")),
                research_ubertip: Some(String::from("Burns more.")),
                code: Some("AHfs"),
                morph_unit: Some("hfoo"),
                off_state: OffStateRecord {
                    tip: Some(String::from("Stop")),
                    ..OffStateRecord::default()
                },
            }
        }
    }

    #[test]
    fn an_ability_reads_from_its_text() {
        let record = fixture::record_factory();

        let document: AbilityDocument<'static> = serde_json::from_str(DOCUMENT_TEXT).unwrap();

        assert_eq!(AbilityRecord::from(document), record);
    }

    #[test]
    fn an_ability_serializes_as_its_text() {
        let record = fixture::record_factory();

        let document = AbilityDocument::from(record);

        let text = serde_json::to_string(&document).unwrap();
        assert_eq!(text, DOCUMENT_TEXT);
    }
}
