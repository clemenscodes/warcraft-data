pub mod definition;

use crate::catalog_destination::record::coordinate::Coordinate;
use crate::catalog_destination::record::race::Race;
use definition::DefinitionRecord;
use domain_driven_design_application::layer::{ApplicationLayer, Layer};
use extraction_core_record::identity::RecordIdentity;
use extraction_core_record::objects::object;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct ObjectRecord {
    pub identity: String,
    pub names: Vec<String>,
    pub icons: Vec<String>,
    pub race: Option<Race>,
    pub definition: DefinitionRecord,
    pub tips: Vec<String>,
    pub ubertips: Vec<String>,
    pub off_tip: Option<String>,
    pub off_ubertip: Option<String>,
    pub default_button_position: Option<Coordinate>,
    pub default_research_button_position: Option<Coordinate>,
}

impl Layer for ObjectRecord {
    type Layer = ApplicationLayer;
}

impl From<(RecordIdentity, object::ObjectRecord)> for ObjectRecord {
    fn from((identity, record): (RecordIdentity, object::ObjectRecord)) -> Self {
        let object::ObjectRecord {
            names,
            icons,
            race,
            definition,
            tips,
            ubertips,
            off_tip,
            off_ubertip,
            default_button_position,
            default_research_button_position,
        } = record;
        Self {
            identity: String::from(identity),
            names,
            icons,
            race: race.map(Race::from),
            definition: DefinitionRecord::from(definition),
            tips,
            ubertips,
            off_tip,
            off_ubertip,
            default_button_position: default_button_position.map(Coordinate::from),
            default_research_button_position: default_research_button_position
                .map(Coordinate::from),
        }
    }
}
