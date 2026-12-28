pub(crate) mod definition;

use crate::translation::coordinate::CoordinateTranslation;
use definition::DefinitionTranslation;
use domain_driven_design_application::anti_corruption_layer::AntiCorruptionLayer;
use domain_driven_design_application::layer::{InfrastructureLayer, Layer};
use extraction_application::catalog_destination::record::{object, race};
use warcraft_application::catalog::record::object::ObjectRecord;
use warcraft_application::catalog::record::object::definition::DefinitionRecord;
use warcraft_application::race::Race;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Copy)]
pub(crate) struct ObjectTranslation<'record> {
    object: &'record object::ObjectRecord,
}

impl Layer for ObjectTranslation<'_> {
    type Layer = InfrastructureLayer;
}

impl AntiCorruptionLayer for ObjectTranslation<'_> {}

impl<'record> From<&'record object::ObjectRecord> for ObjectTranslation<'record> {
    fn from(object: &'record object::ObjectRecord) -> Self {
        Self { object }
    }
}

impl ObjectTranslation<'_> {
    fn translate_race(race: race::Race) -> Race {
        match race {
            race::Race::Human => Race::Human,
            race::Race::NightElf => Race::NightElf,
            race::Race::Orc => Race::Orc,
            race::Race::Undead => Race::Undead,
            race::Race::Neutral => Race::Neutral,
        }
    }
}

impl<'record> From<ObjectTranslation<'record>> for ObjectRecord<'record> {
    fn from(translation: ObjectTranslation<'record>) -> Self {
        let object::ObjectRecord {
            identity,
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
        } = translation.object;
        let definition = DefinitionTranslation::from(definition);
        let button_position = CoordinateTranslation::translate_position(*default_button_position);
        let research_button_position = CoordinateTranslation::translate_position(
            *default_research_button_position,
        );
        Self {
            identity,
            names: names.clone(),
            icons: icons.clone(),
            race: race.map(ObjectTranslation::translate_race),
            default_button_position: button_position,
            default_research_button_position: research_button_position,
            tip_levels: tips.clone(),
            ubertip_levels: ubertips.clone(),
            off_tip: off_tip.clone(),
            off_ubertip: off_ubertip.clone(),
            definition: DefinitionRecord::from(definition),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_race_has_its_counterpart() {
        let races = [
            race::Race::Human,
            race::Race::NightElf,
            race::Race::Orc,
            race::Race::Undead,
            race::Race::Neutral,
        ];

        let counterparts = races.map(ObjectTranslation::translate_race);

        let expectation = [
            Race::Human,
            Race::NightElf,
            Race::Orc,
            Race::Undead,
            Race::Neutral,
        ];
        assert_eq!(counterparts, expectation);
    }
}
