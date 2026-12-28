use crate::catalog::Catalog;
use crate::identity::ObjectIdentity;
use domain_driven_design_application::layer::{ApplicationLayer, Layer};
use domain_driven_design_application::read_model::ReadModel;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Default)]
pub struct ReplacementUnits {
    content: keybind_core_command_card::ReplacementUnits,
}

impl Layer for ReplacementUnits {
    type Layer = ApplicationLayer;
}

impl ReadModel for ReplacementUnits {}

impl From<(&Catalog, ObjectIdentity)> for ReplacementUnits {
    fn from((catalog, structure): (&Catalog, ObjectIdentity)) -> Self {
        let core_structure = keybind_core_identity::ObjectIdentity::from(structure);
        let core_catalog = catalog.content();
        Self {
            content: keybind_core_command_card::ReplacementUnits::from((
                core_catalog,
                core_structure,
            )),
        }
    }
}

impl ReplacementUnits {
    pub fn maybe_replacement_unit(&self, trained_unit: ObjectIdentity) -> Option<ObjectIdentity> {
        let core_unit = keybind_core_identity::ObjectIdentity::from(trained_unit);
        let replacement_unit = self.content.maybe_replacement_unit(core_unit);
        replacement_unit.map(ObjectIdentity::from)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::game::record::GameRecord;
    use crate::game::record::object::ObjectRecord;
    use crate::game::record::object::definition::DefinitionRecord;
    use crate::game::record::object::definition::unit::{UnitKind, UnitRecord};
    use crate::game::record::unit_swap::UnitSwapRecord;

    #[test]
    fn a_trained_unit_has_the_unit_that_replaces_it() {
        let [structure, former_unit, replacement_unit] = ["obar", "ohun", "otbk"]
            .map(ObjectIdentity::new);
        let unit = UnitRecord {
            kind: UnitKind::Structure,
            trained_units: vec![former_unit, replacement_unit],
            ..UnitRecord::default()
        };
        let structure_record = ObjectRecord {
            identity: structure,
            definition: DefinitionRecord::Unit { unit },
            ..ObjectRecord::default()
        };
        let unit_records = [former_unit, replacement_unit].map(|identity| ObjectRecord {
            identity,
            icons: vec![String::from("commandbuttons/btn.blp")],
            default_button_position: "0,0".parse().ok(),
            ..ObjectRecord::default()
        });
        let catalog = Catalog::from(GameRecord {
            objects: unit_records.into_iter().chain([structure_record]).collect(),
            unit_swaps: vec![UnitSwapRecord {
                former_unit,
                replacement_unit,
            }],
            ..GameRecord::default()
        });

        let replacement_units = ReplacementUnits::from((&catalog, structure));

        let units = [former_unit, replacement_unit]
            .map(|trained_unit| replacement_units.maybe_replacement_unit(trained_unit));
        assert_eq!(units, [Some(replacement_unit), None]);
    }
}
