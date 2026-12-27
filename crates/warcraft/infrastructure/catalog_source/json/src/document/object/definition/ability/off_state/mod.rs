use crate::document::coordinate::CoordinateRecord;
use crate::document::default_value::DefaultValue;
use domain_driven_design_core::layer::{InfrastructureLayer, Layer};
use serde::{Deserialize, Serialize};
use warcraft_core_ability::{OffState, OffStateBlueprint};
use warcraft_core_grid::Coordinate;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Default, Deserialize, Serialize)]
#[serde(default, deny_unknown_fields)]
pub struct OffStateRecord {
    #[serde(skip_serializing_if = "DefaultValue::is_default_value")]
    pub button_position: Option<CoordinateRecord>,
    #[serde(skip_serializing_if = "DefaultValue::is_default_value")]
    pub tip: Option<String>,
    #[serde(skip_serializing_if = "DefaultValue::is_default_value")]
    pub ubertip: Option<String>,
    #[serde(skip_serializing_if = "DefaultValue::is_default_value")]
    pub icon: Option<String>,
}

impl Layer for OffStateRecord {
    type Layer = InfrastructureLayer;
}

impl From<&OffState> for OffStateRecord {
    fn from(off_state: &OffState) -> Self {
        let button_position = off_state.maybe_button_position();
        Self {
            button_position: button_position.map(CoordinateRecord::from),
            tip: off_state.maybe_tip().map(String::from),
            ubertip: off_state.maybe_ubertip().map(String::from),
            icon: off_state.maybe_icon().map(String::from),
        }
    }
}

impl From<OffStateRecord> for OffState {
    fn from(record: OffStateRecord) -> Self {
        let OffStateRecord {
            button_position,
            tip,
            ubertip,
            icon,
        } = record;
        Self::from(OffStateBlueprint {
            button_position: button_position.map(Coordinate::from),
            tip,
            ubertip,
            icon,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_off_state_reads_from_its_text() {
        let text = r#"{"button_position":"3,1","tip":"Stop","ubertip":"Stops the spell.","icon":"commandbuttons/btnstop.blp"}"#;
        let definition = OffState::from(OffStateBlueprint {
            button_position: "3,1".parse().ok(),
            tip: Some(String::from("Stop")),
            ubertip: Some(String::from("Stops the spell.")),
            icon: Some(String::from("commandbuttons/btnstop.blp")),
        });

        let record: OffStateRecord = serde_json::from_str(text).unwrap();

        assert_eq!(OffState::from(record), definition);
    }

    #[test]
    fn an_off_state_serializes_as_its_text() {
        let definition = OffState::from(OffStateBlueprint {
            button_position: "3,1".parse().ok(),
            tip: Some(String::from("Stop")),
            ubertip: Some(String::from("Stops the spell.")),
            icon: Some(String::from("commandbuttons/btnstop.blp")),
        });

        let record = OffStateRecord::from(&definition);

        let text = serde_json::to_string(&record).unwrap();
        assert_eq!(
            text,
            r#"{"button_position":"3,1","tip":"Stop","ubertip":"Stops the spell.","icon":"commandbuttons/btnstop.blp"}"#
        );
    }
}
