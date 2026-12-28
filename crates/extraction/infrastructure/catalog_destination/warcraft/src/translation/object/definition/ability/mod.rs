use crate::translation::coordinate::CoordinateTranslation;
use domain_driven_design_application::anti_corruption_layer::AntiCorruptionLayer;
use domain_driven_design_application::layer::{InfrastructureLayer, Layer};
use extraction_application::catalog_destination::record::object::definition::ability;
use extraction_application::catalog_destination::record::object::definition::ability::{
    class, off_state,
};
use warcraft_application::ability::AbilityClass;
use warcraft_application::catalog::record::object::definition::ability::AbilityRecord;
use warcraft_application::catalog::record::object::definition::ability::off_state::OffStateRecord;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Copy)]
pub(crate) struct AbilityTranslation<'record> {
    ability: &'record ability::AbilityRecord,
}

impl Layer for AbilityTranslation<'_> {
    type Layer = InfrastructureLayer;
}

impl AntiCorruptionLayer for AbilityTranslation<'_> {}

impl<'record> From<&'record ability::AbilityRecord> for AbilityTranslation<'record> {
    fn from(ability: &'record ability::AbilityRecord) -> Self {
        Self { ability }
    }
}

impl AbilityTranslation<'_> {
    fn translate_class(class: class::AbilityClass) -> AbilityClass {
        match class {
            class::AbilityClass::Standard => AbilityClass::Standard,
            class::AbilityClass::Ultimate => AbilityClass::Ultimate,
        }
    }

    fn translate_off_state(off_state: &off_state::OffState) -> OffStateRecord {
        let off_state::OffState {
            button_position,
            tip,
            ubertip,
            icon,
        } = off_state;
        OffStateRecord {
            button_position: CoordinateTranslation::translate_position(*button_position),
            tip: tip.clone(),
            ubertip: ubertip.clone(),
            icon: icon.clone(),
        }
    }
}

impl<'record> From<AbilityTranslation<'record>> for AbilityRecord<'record> {
    fn from(translation: AbilityTranslation<'record>) -> Self {
        let ability::AbilityRecord {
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
        } = translation.ability;
        let button_position = CoordinateTranslation::translate_position(*default_button_position);
        let research_button_position = CoordinateTranslation::translate_position(
            *default_research_button_position,
        );
        Self {
            maximum_level: *maximum_level,
            class: AbilityTranslation::translate_class(*class),
            cooldowns: *cooldowns,
            evasion_chances: *evasion_chances,
            default_button_position: button_position,
            default_research_button_position: research_button_position,
            ubertip: ubertip.clone(),
            research_ubertip: research_ubertip.clone(),
            code: code.as_deref(),
            morph_unit: morph_unit.as_deref(),
            off_state: AbilityTranslation::translate_off_state(off_state),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_class_has_its_counterpart() {
        let classes = [class::AbilityClass::Standard, class::AbilityClass::Ultimate];

        let counterparts = classes.map(AbilityTranslation::translate_class);

        let expectation = [AbilityClass::Standard, AbilityClass::Ultimate];
        assert_eq!(counterparts, expectation);
    }
}
