pub mod definition;
pub mod race;

use crate::document::coordinate::CoordinateDocument;
use crate::document::default_value::DefaultValue;
use definition::DefinitionDocument;
use domain_driven_design_application::layer::{InfrastructureLayer, Layer};
use race::RaceDocument;
use serde::{Deserialize, Serialize};
use warcraft_application::catalog::record::object::ObjectRecord;
use warcraft_application::catalog::record::object::definition::DefinitionRecord;
use warcraft_application::grid::Coordinate;
use warcraft_application::race::Race;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct ObjectDocument<'text> {
    pub identity: &'text str,
    #[serde(default, skip_serializing_if = "DefaultValue::is_default_value")]
    pub names: Vec<String>,
    #[serde(default, skip_serializing_if = "DefaultValue::is_default_value")]
    pub icons: Vec<String>,
    #[serde(default, skip_serializing_if = "DefaultValue::is_default_value")]
    pub race: Option<RaceDocument>,
    #[serde(default, skip_serializing_if = "DefaultValue::is_default_value")]
    pub default_button_position: Option<CoordinateDocument>,
    #[serde(default, skip_serializing_if = "DefaultValue::is_default_value")]
    pub default_research_button_position: Option<CoordinateDocument>,
    #[serde(default, skip_serializing_if = "DefaultValue::is_default_value")]
    pub tip_levels: Vec<String>,
    #[serde(default, skip_serializing_if = "DefaultValue::is_default_value")]
    pub ubertip_levels: Vec<String>,
    #[serde(default, skip_serializing_if = "DefaultValue::is_default_value")]
    pub off_tip: Option<String>,
    #[serde(default, skip_serializing_if = "DefaultValue::is_default_value")]
    pub off_ubertip: Option<String>,
    #[serde(borrow)]
    pub definition: DefinitionDocument<'text>,
}

impl Layer for ObjectDocument<'_> {
    type Layer = InfrastructureLayer;
}

impl<'text> From<ObjectRecord<'text>> for ObjectDocument<'text> {
    fn from(record: ObjectRecord<'text>) -> Self {
        let ObjectRecord {
            identity,
            names,
            icons,
            race,
            default_button_position,
            default_research_button_position,
            tip_levels,
            ubertip_levels,
            off_tip,
            off_ubertip,
            definition,
        } = record;
        Self {
            identity,
            names,
            icons,
            race: race.map(RaceDocument::from),
            default_button_position: default_button_position.map(CoordinateDocument::from),
            default_research_button_position: default_research_button_position
                .map(CoordinateDocument::from),
            tip_levels,
            ubertip_levels,
            off_tip,
            off_ubertip,
            definition: DefinitionDocument::from(definition),
        }
    }
}

impl<'text> From<ObjectDocument<'text>> for ObjectRecord<'text> {
    fn from(document: ObjectDocument<'text>) -> Self {
        let ObjectDocument {
            identity,
            names,
            icons,
            race,
            default_button_position,
            default_research_button_position,
            tip_levels,
            ubertip_levels,
            off_tip,
            off_ubertip,
            definition,
        } = document;
        Self {
            identity,
            names,
            icons,
            race: race.map(Race::from),
            default_button_position: default_button_position.map(Coordinate::from),
            default_research_button_position: default_research_button_position
                .map(Coordinate::from),
            tip_levels,
            ubertip_levels,
            off_tip,
            off_ubertip,
            definition: DefinitionRecord::from(definition),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use warcraft_application::catalog::record::object::definition::upgrade::UpgradeRecord;
    use warcraft_application::grid::{Column, Row};

    const DOCUMENT_TEXT: &str = r#"{"identity":"ebal","names":["Glaive Thrower"],"icons":["commandbuttons/btnglaivethrower.blp"],"race":"night_elf","default_button_position":"2,0","default_research_button_position":"3,0","tip_levels":["Train"],"ubertip_levels":["Throws."],"off_tip":"Stop","off_ubertip":"Stops.","definition":{"upgrade":{"maximum_level":2}}}"#;

    mod fixture {
        use super::*;

        pub(super) fn record_factory() -> ObjectRecord<'static> {
            ObjectRecord {
                identity: "ebal",
                names: vec![String::from("Glaive Thrower")],
                icons: vec![String::from("commandbuttons/btnglaivethrower.blp")],
                race: Some(Race::NightElf),
                default_button_position: Some(Coordinate::from((Column::RightCenter, Row::Top))),
                default_research_button_position: Some(Coordinate::from((
                    Column::RightEdge,
                    Row::Top,
                ))),
                tip_levels: vec![String::from("Train")],
                ubertip_levels: vec![String::from("Throws.")],
                off_tip: Some(String::from("Stop")),
                off_ubertip: Some(String::from("Stops.")),
                definition: DefinitionRecord::from(UpgradeRecord { maximum_level: 2 }),
            }
        }
    }

    #[test]
    fn an_object_reads_from_its_text() {
        let record = fixture::record_factory();

        let document: ObjectDocument<'static> = serde_json::from_str(DOCUMENT_TEXT).unwrap();

        assert_eq!(ObjectRecord::from(document), record);
    }

    #[test]
    fn an_object_serializes_as_its_text() {
        let record = fixture::record_factory();

        let document = ObjectDocument::from(record);

        let text = serde_json::to_string(&document).unwrap();
        assert_eq!(text, DOCUMENT_TEXT);
    }
}
