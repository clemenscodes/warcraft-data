pub mod definition;

use crate::coordinate::Coordinate;
use crate::game::record::object::definition::DefinitionRecord;
use crate::identity::ObjectIdentity;
use domain_driven_design_application::layer::{ApplicationLayer, Layer};
use keybind_core_object::{
    Object, ObjectBlueprint, ObjectDefinition, ObjectText, ObjectTextBlueprint,
};

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Default)]
pub struct ObjectRecord {
    pub identity: ObjectIdentity,
    pub names: Vec<String>,
    pub icons: Vec<String>,
    pub default_button_position: Option<Coordinate>,
    pub default_research_button_position: Option<Coordinate>,
    pub tip_levels: Vec<String>,
    pub ubertip_levels: Vec<String>,
    pub off_tip: Option<String>,
    pub off_ubertip: Option<String>,
    pub definition: DefinitionRecord,
}

impl Layer for ObjectRecord {
    type Layer = ApplicationLayer;
}

impl From<ObjectRecord> for Object {
    fn from(object_record: ObjectRecord) -> Self {
        let ObjectRecord {
            identity,
            names,
            icons,
            default_button_position,
            default_research_button_position,
            tip_levels,
            ubertip_levels,
            off_tip,
            off_ubertip,
            definition,
        } = object_record;
        let text = ObjectText::from(ObjectTextBlueprint {
            tip_levels,
            ubertip_levels,
            off_tip,
            off_ubertip,
        });
        Self::from(ObjectBlueprint {
            identity: keybind_core_identity::ObjectIdentity::from(identity),
            names,
            icons,
            definition: ObjectDefinition::from(definition),
            text,
            default_button_position: default_button_position
                .map(keybind_core_grid::Coordinate::from),
            default_research_button_position: default_research_button_position
                .map(keybind_core_grid::Coordinate::from),
        })
    }
}
