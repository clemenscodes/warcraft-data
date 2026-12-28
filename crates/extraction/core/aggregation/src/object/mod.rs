use crate::source::ObjectSource;
use crate::source::tooltip::Tooltip;
use alloc::string::String;
use alloc::vec::Vec;
use domain_driven_design_application::layer::{DomainLayer, Layer};
use domain_driven_design_application::value_object::ValueObject;
use extraction_core_record::objects::ObjectRecords;
use extraction_core_record::objects::object::ObjectRecord;
use extraction_core_record::objects::object::definition::DefinitionRecord;
use extraction_core_record::race::Race;
use extraction_core_rule::object::position::ButtonPositions;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub(crate) struct ObjectDraft<'source> {
    pub(crate) source: ObjectSource<'source>,
    pub(crate) names: Vec<String>,
    pub(crate) icons: Vec<String>,
    pub(crate) race: Option<Race>,
    pub(crate) definition: DefinitionRecord,
}

impl Layer for ObjectDraft<'_> {
    type Layer = DomainLayer;
}

impl ValueObject for ObjectDraft<'_> {}

impl From<ObjectDraft<'_>> for ObjectRecord {
    fn from(draft: ObjectDraft<'_>) -> Self {
        let ObjectDraft {
            source,
            names,
            icons,
            race,
            definition,
        } = draft;
        let positions = match &definition {
            DefinitionRecord::Unit { .. }
            | DefinitionRecord::Upgrade { .. }
            | DefinitionRecord::Item { .. } => source.button_positions(),
            DefinitionRecord::Ability { .. } | DefinitionRecord::Command { .. } => {
                ButtonPositions::default()
            }
        };
        let Tooltip {
            tips,
            ubertips,
            off_tip,
            off_ubertip,
        } = source.resolve_tooltip();
        Self {
            names,
            icons,
            race,
            definition,
            tips,
            ubertips,
            off_tip,
            off_ubertip,
            default_button_position: positions.position,
            default_research_button_position: positions.research_position,
        }
    }
}

impl<'source> FromIterator<ObjectDraft<'source>> for ObjectRecords {
    fn from_iter<Sequence: IntoIterator<Item = ObjectDraft<'source>>>(sequence: Sequence) -> Self {
        sequence
            .into_iter()
            .map(|draft| (draft.source.identity(), ObjectRecord::from(draft)))
            .collect()
    }
}
