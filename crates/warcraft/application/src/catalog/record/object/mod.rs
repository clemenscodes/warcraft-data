pub mod definition;

use crate::grid::Coordinate;
use crate::race::Race;
use definition::DefinitionRecord;
use domain_driven_design_application::layer::{ApplicationLayer, Layer};
use warcraft_core_identity::ObjectIdentity;
use warcraft_core_object::{
    Object, ObjectBlueprint, ObjectDefinition, ObjectText, ObjectTextBlueprint,
};

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Default)]
pub struct ObjectRecord<'text> {
    pub identity: &'text str,
    pub names: Vec<String>,
    pub icons: Vec<String>,
    pub race: Option<Race>,
    pub default_button_position: Option<Coordinate>,
    pub default_research_button_position: Option<Coordinate>,
    pub tip_levels: Vec<String>,
    pub ubertip_levels: Vec<String>,
    pub off_tip: Option<String>,
    pub off_ubertip: Option<String>,
    pub definition: DefinitionRecord<'text>,
}

impl Layer for ObjectRecord<'_> {
    type Layer = ApplicationLayer;
}

impl From<ObjectRecord<'static>> for Object {
    fn from(record: ObjectRecord<'static>) -> Self {
        let ObjectRecord {
            identity,
            names,
            icons,
            race,
            default_button_position,
            tip_levels,
            ubertip_levels,
            definition,
            ..
        } = record;
        let text = ObjectText::from(ObjectTextBlueprint {
            tip_levels,
            ubertip_levels,
        });
        Self::from(ObjectBlueprint {
            identity: ObjectIdentity::from(identity),
            names,
            icons,
            race: race.map(warcraft_core_race::Race::from),
            definition: ObjectDefinition::from(definition),
            text,
            default_button_position: default_button_position
                .map(warcraft_core_grid::Coordinate::from),
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::catalog::record::object::definition::DefinitionRecord;
    use crate::catalog::record::object::definition::upgrade::UpgradeRecord;
    use crate::grid::{Column, Row};
    use warcraft_core_upgrade::UpgradeDefinition;

    #[test]
    fn the_record_of_an_object_converts_into_its_counterpart_of_the_core() {
        let record = ObjectRecord {
            identity: "ebal",
            names: vec![String::from("Glaive Thrower")],
            icons: vec![String::from("commandbuttons/btnglaivethrower.blp")],
            race: Some(Race::NightElf),
            default_button_position: Some(Coordinate::from((Column::RightCenter, Row::Top))),
            default_research_button_position: Some(Coordinate::from((Column::RightEdge, Row::Top))),
            tip_levels: vec![String::from("Train")],
            ubertip_levels: vec![String::from("Throws.")],
            off_tip: Some(String::from("Stop")),
            off_ubertip: Some(String::from("Stops.")),
            definition: DefinitionRecord::from(UpgradeRecord { maximum_level: 2 }),
        };

        let counterpart = Object::from(record);

        let expectation = Object::from(ObjectBlueprint {
            identity: ObjectIdentity::from("ebal"),
            names: vec![String::from("Glaive Thrower")],
            icons: vec![String::from("commandbuttons/btnglaivethrower.blp")],
            race: Some(warcraft_core_race::Race::NightElf),
            definition: ObjectDefinition::from(UpgradeDefinition::from(2)),
            text: ObjectText::from(ObjectTextBlueprint {
                tip_levels: vec![String::from("Train")],
                ubertip_levels: vec![String::from("Throws.")],
            }),
            default_button_position: "2,0".parse().ok(),
        });
        assert_eq!(counterpart, expectation);
    }
}
