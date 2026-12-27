pub mod definition;
pub mod race;

use crate::document::coordinate::CoordinateRecord;
use crate::document::default_value::DefaultValue;
use definition::DefinitionRecord;
use domain_driven_design_core::layer::{InfrastructureLayer, Layer};
use race::RaceRecord;
use serde::{Deserialize, Serialize};
use warcraft_core_grid::Coordinate;
use warcraft_core_identity::ObjectIdentity;
use warcraft_core_object::{
    Object, ObjectBlueprint, ObjectDefinition, ObjectText, ObjectTextBlueprint,
};
use warcraft_core_race::Race;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct ObjectRecord<'text> {
    pub identity: &'text str,
    #[serde(default, skip_serializing_if = "DefaultValue::is_default_value")]
    pub names: Vec<String>,
    #[serde(default, skip_serializing_if = "DefaultValue::is_default_value")]
    pub icons: Vec<String>,
    #[serde(default, skip_serializing_if = "DefaultValue::is_default_value")]
    pub race: Option<RaceRecord>,
    #[serde(default, skip_serializing_if = "DefaultValue::is_default_value")]
    pub default_button_position: Option<CoordinateRecord>,
    #[serde(default, skip_serializing_if = "DefaultValue::is_default_value")]
    pub default_research_button_position: Option<CoordinateRecord>,
    #[serde(default, skip_serializing_if = "DefaultValue::is_default_value")]
    pub tip_levels: Vec<String>,
    #[serde(default, skip_serializing_if = "DefaultValue::is_default_value")]
    pub ubertip_levels: Vec<String>,
    #[serde(default, skip_serializing_if = "DefaultValue::is_default_value")]
    pub off_tip: Option<String>,
    #[serde(default, skip_serializing_if = "DefaultValue::is_default_value")]
    pub off_ubertip: Option<String>,
    #[serde(borrow)]
    pub definition: DefinitionRecord<'text>,
}

impl Layer for ObjectRecord<'_> {
    type Layer = InfrastructureLayer;
}

impl From<ObjectRecord<'static>> for Object {
    fn from(record: ObjectRecord<'static>) -> Self {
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
        let text = ObjectText::from(ObjectTextBlueprint {
            tip_levels,
            ubertip_levels,
            off_tip,
            off_ubertip,
        });
        Self::from(ObjectBlueprint {
            identity: ObjectIdentity::from(identity),
            names,
            icons,
            race: race.map(Race::from),
            definition: ObjectDefinition::from(definition),
            text,
            default_button_position: default_button_position.map(Coordinate::from),
            default_research_button_position: default_research_button_position
                .map(Coordinate::from),
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_object_reads_from_its_text() {
        let text = r#"{"identity":"ebal","names":["Glaive Thrower"],"icons":["commandbuttons/btnglaivethrower.blp"],"race":"night_elf","default_button_position":"2,0","default_research_button_position":"3,0","tip_levels":["Train"],"ubertip_levels":["Throws."],"off_tip":"Stop","off_ubertip":"Stops.","definition":{"upgrade":{"maximum_level":2}}}"#;

        let record: ObjectRecord<'static> = serde_json::from_str(text).unwrap();

        let object = Object::from(record.clone());
        let object_text = ObjectText::from(ObjectTextBlueprint {
            tip_levels: vec![String::from("Train")],
            ubertip_levels: vec![String::from("Throws.")],
            off_tip: Some(String::from("Stop")),
            off_ubertip: Some(String::from("Stops.")),
        });
        let expectation = Object::from(ObjectBlueprint {
            identity: ObjectIdentity::from("ebal"),
            names: vec![String::from("Glaive Thrower")],
            icons: vec![String::from("commandbuttons/btnglaivethrower.blp")],
            race: Some(Race::NightElf),
            definition: ObjectDefinition::from(record.definition.clone()),
            text: object_text,
            default_button_position: "2,0".parse().ok(),
            default_research_button_position: "3,0".parse().ok(),
        });
        assert_eq!(object, expectation);
        assert_eq!(serde_json::to_string(&record).unwrap(), text);
    }
}
