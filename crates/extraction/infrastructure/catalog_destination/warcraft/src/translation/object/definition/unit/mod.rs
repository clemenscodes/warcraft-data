pub(crate) mod combat;
pub(crate) mod hero;
pub(crate) mod mana_pool;

use combat::CombatTranslation;
use domain_driven_design_application::anti_corruption_layer::AntiCorruptionLayer;
use domain_driven_design_application::layer::{InfrastructureLayer, Layer};
use extraction_application::catalog_destination::record::object::definition::unit;
use extraction_application::catalog_destination::record::object::definition::unit::editor::{
    presence, visibility,
};
use extraction_application::catalog_destination::record::object::definition::unit::{
    kind, mode, specialty,
};
use hero::HeroTranslation;
use warcraft_application::catalog::record::object::definition::unit::UnitRecord;
use warcraft_application::catalog::record::object::definition::unit::combat::CombatRecord;
use warcraft_application::catalog::record::object::definition::unit::hero::HeroRecord;
use warcraft_application::unit::editor::{EditorPresence, EditorVisibility};
use warcraft_application::unit::{UnitKind, UnitMode, UnitSpecialty};

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Copy)]
pub(crate) struct UnitTranslation<'record> {
    unit: &'record unit::UnitRecord,
}

impl Layer for UnitTranslation<'_> {
    type Layer = InfrastructureLayer;
}

impl AntiCorruptionLayer for UnitTranslation<'_> {}

impl<'record> From<&'record unit::UnitRecord> for UnitTranslation<'record> {
    fn from(unit: &'record unit::UnitRecord) -> Self {
        Self { unit }
    }
}

impl<'record> UnitTranslation<'record> {
    fn translate_kind(kind: kind::UnitKind) -> UnitKind {
        match kind {
            kind::UnitKind::Soldier => UnitKind::Soldier,
            kind::UnitKind::Worker => UnitKind::Worker,
            kind::UnitKind::Hero => UnitKind::Hero,
            kind::UnitKind::Structure => UnitKind::Structure,
        }
    }

    fn translate_mode(mode: mode::UnitMode) -> UnitMode {
        match mode {
            mode::UnitMode::Melee => UnitMode::Melee,
            mode::UnitMode::Campaign => UnitMode::Campaign,
        }
    }

    fn translate_specialty(specialty: specialty::UnitSpecialty) -> UnitSpecialty {
        match specialty {
            specialty::UnitSpecialty::Specialty => UnitSpecialty::Specialty,
            specialty::UnitSpecialty::Standard => UnitSpecialty::Standard,
        }
    }

    fn translate_presence(presence: presence::EditorPresence) -> EditorPresence {
        match presence {
            presence::EditorPresence::Presence => EditorPresence::Presence,
            presence::EditorPresence::Absence => EditorPresence::Absence,
        }
    }

    fn translate_visibility(visibility: visibility::EditorVisibility) -> EditorVisibility {
        match visibility {
            visibility::EditorVisibility::Visibility => EditorVisibility::Visibility,
            visibility::EditorVisibility::Concealment => EditorVisibility::Concealment,
        }
    }

    fn translate_identities(identities: &'record [String]) -> Vec<&'record str> {
        identities.iter().map(String::as_str).collect()
    }
}

impl<'record> From<UnitTranslation<'record>> for UnitRecord<'record> {
    fn from(translation: UnitTranslation<'record>) -> Self {
        let unit::UnitRecord {
            kind,
            construction_time,
            level,
            gold_cost,
            abilities,
            hero_abilities,
            researches,
            structures,
            trained_units,
            sold_items,
            sold_units,
            mode,
            editor_presence,
            editor_visibility,
            specialty,
            combat,
            hero_attributes,
        } = translation.unit;
        let combat = CombatTranslation::from(*combat);
        let hero_attributes = hero_attributes.map(HeroTranslation::from);
        Self {
            kind: UnitTranslation::translate_kind(*kind),
            construction_time: *construction_time,
            level: *level,
            gold_cost: *gold_cost,
            abilities: UnitTranslation::translate_identities(abilities),
            hero_abilities: UnitTranslation::translate_identities(hero_abilities),
            researches: UnitTranslation::translate_identities(researches),
            structures: UnitTranslation::translate_identities(structures),
            trained_units: UnitTranslation::translate_identities(trained_units),
            sold_items: UnitTranslation::translate_identities(sold_items),
            sold_units: UnitTranslation::translate_identities(sold_units),
            mode: UnitTranslation::translate_mode(*mode),
            editor_presence: UnitTranslation::translate_presence(*editor_presence),
            editor_visibility: UnitTranslation::translate_visibility(*editor_visibility),
            specialty: UnitTranslation::translate_specialty(*specialty),
            combat: CombatRecord::from(combat),
            hero_attributes: hero_attributes.map(HeroRecord::from),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_kind_has_its_counterpart() {
        let kinds = [
            kind::UnitKind::Soldier,
            kind::UnitKind::Worker,
            kind::UnitKind::Hero,
            kind::UnitKind::Structure,
        ];

        let counterparts = kinds.map(UnitTranslation::translate_kind);

        let expectation = [
            UnitKind::Soldier,
            UnitKind::Worker,
            UnitKind::Hero,
            UnitKind::Structure,
        ];
        assert_eq!(counterparts, expectation);
    }

    #[test]
    fn every_mode_has_its_counterpart() {
        let modes = [mode::UnitMode::Melee, mode::UnitMode::Campaign];

        let counterparts = modes.map(UnitTranslation::translate_mode);

        let expectation = [UnitMode::Melee, UnitMode::Campaign];
        assert_eq!(counterparts, expectation);
    }

    #[test]
    fn every_specialty_has_its_counterpart() {
        let specialties = [
            specialty::UnitSpecialty::Specialty,
            specialty::UnitSpecialty::Standard,
        ];

        let counterparts = specialties.map(UnitTranslation::translate_specialty);

        let expectation = [UnitSpecialty::Specialty, UnitSpecialty::Standard];
        assert_eq!(counterparts, expectation);
    }

    #[test]
    fn every_presence_has_its_counterpart() {
        let presences = [
            presence::EditorPresence::Presence,
            presence::EditorPresence::Absence,
        ];

        let counterparts = presences.map(UnitTranslation::translate_presence);

        let expectation = [EditorPresence::Presence, EditorPresence::Absence];
        assert_eq!(counterparts, expectation);
    }

    #[test]
    fn every_visibility_has_its_counterpart() {
        let visibilities = [
            visibility::EditorVisibility::Visibility,
            visibility::EditorVisibility::Concealment,
        ];

        let counterparts = visibilities.map(UnitTranslation::translate_visibility);

        let expectation = [EditorVisibility::Visibility, EditorVisibility::Concealment];
        assert_eq!(counterparts, expectation);
    }
}
