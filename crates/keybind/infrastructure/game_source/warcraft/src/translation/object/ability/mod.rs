use crate::translation::GameTranslation;
use crate::translation::coordinate::CoordinateTranslation;
use domain_driven_design_application::anti_corruption_layer::AntiCorruptionLayer;
use domain_driven_design_application::layer::{InfrastructureLayer, Layer};
use keybind_application::game::record::object::definition::ability::{
    AbilityClass, AbilityRecord, OffStateRecord,
};
use keybind_application::identity::ObjectIdentity;
use warcraft_application::ability::AbilityClass as CatalogClass;
use warcraft_application::catalog::Catalog;
use warcraft_application::catalog::record::object::definition::ability;
use warcraft_application::catalog::record::object::definition::ability::off_state;
use warcraft_application::identity;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub(crate) struct AbilityTranslation<'catalog> {
    catalog: &'catalog Catalog,
    object_identity: identity::ObjectIdentity,
    ability_record: ability::AbilityRecord<'static>,
}

impl Layer for AbilityTranslation<'_> {
    type Layer = InfrastructureLayer;
}

impl AntiCorruptionLayer for AbilityTranslation<'_> {}

impl<'catalog>
    From<(
        &'catalog Catalog,
        identity::ObjectIdentity,
        ability::AbilityRecord<'static>,
    )> for AbilityTranslation<'catalog>
{
    fn from(
        (catalog, object_identity, ability_record): (
            &'catalog Catalog,
            identity::ObjectIdentity,
            ability::AbilityRecord<'static>,
        ),
    ) -> Self {
        Self {
            catalog,
            object_identity,
            ability_record,
        }
    }
}

impl AbilityTranslation<'_> {
    fn translate_class(class: CatalogClass) -> AbilityClass {
        match class {
            CatalogClass::Standard => AbilityClass::Standard,
            CatalogClass::Ultimate => AbilityClass::Ultimate,
        }
    }

    fn translate_off_state(off_state_record: off_state::OffStateRecord) -> OffStateRecord {
        let off_state::OffStateRecord {
            button_position,
            tip,
            ubertip,
            icon,
        } = off_state_record;
        OffStateRecord {
            button_position: CoordinateTranslation::translate_position(button_position),
            tip,
            ubertip,
            icon,
        }
    }
}

impl From<AbilityTranslation<'_>> for AbilityRecord {
    fn from(translation: AbilityTranslation<'_>) -> Self {
        let AbilityTranslation {
            catalog,
            object_identity,
            ability_record,
        } = translation;
        let ability::AbilityRecord {
            maximum_level,
            class,
            cooldowns: _,
            evasion_chances: _,
            default_button_position,
            default_research_button_position,
            ubertip,
            research_ubertip,
            code,
            morph_unit,
            off_state,
        } = ability_record;
        let counterparts = catalog.ability_counterparts(object_identity);
        Self {
            maximum_level,
            class: AbilityTranslation::translate_class(class),
            default_button_position: CoordinateTranslation::translate_position(
                default_button_position,
            ),
            default_research_button_position: CoordinateTranslation::translate_position(
                default_research_button_position,
            ),
            ubertip,
            research_ubertip,
            code: code.map(ObjectIdentity::from),
            morph_unit: morph_unit.map(ObjectIdentity::from),
            counterparts: GameTranslation::translate_identities(counterparts),
            off_state: AbilityTranslation::translate_off_state(off_state),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_class_has_its_counterpart() {
        let classes = [CatalogClass::Standard, CatalogClass::Ultimate];

        let counterparts = classes.map(AbilityTranslation::translate_class);

        let expectation = [AbilityClass::Standard, AbilityClass::Ultimate];
        assert_eq!(counterparts, expectation);
    }

    #[test]
    fn an_ability_retains_its_code_its_morph_and_its_off_state() {
        let catalog = Catalog::default();
        let object_identity = identity::ObjectIdentity::new("Amil");
        let ability_record = ability::AbilityRecord {
            maximum_level: 1,
            code: Some("Amil"),
            morph_unit: Some("hmil"),
            off_state: off_state::OffStateRecord {
                button_position: "2,2".parse().ok(),
                tip: Some(String::from("Back to Work")),
                ..off_state::OffStateRecord::default()
            },
            ..ability::AbilityRecord::default()
        };

        let translation = AbilityTranslation::from((&catalog, object_identity, ability_record));

        let expectation = AbilityRecord {
            maximum_level: 1,
            code: Some(ObjectIdentity::new("Amil")),
            morph_unit: Some(ObjectIdentity::new("hmil")),
            off_state: OffStateRecord {
                button_position: "2,2".parse().ok(),
                tip: Some(String::from("Back to Work")),
                ..OffStateRecord::default()
            },
            ..AbilityRecord::default()
        };
        assert_eq!(AbilityRecord::from(translation), expectation);
    }
}
