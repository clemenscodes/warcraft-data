mod ability;
mod unit;

use crate::translation::coordinate::CoordinateTranslation;
use ability::AbilityTranslation;
use domain_driven_design_application::anti_corruption_layer::AntiCorruptionLayer;
use domain_driven_design_application::layer::{InfrastructureLayer, Layer};
use keybind_application::game::record::object::ObjectRecord;
use keybind_application::game::record::object::definition::DefinitionRecord;
use keybind_application::game::record::object::definition::ability::AbilityRecord;
use keybind_application::game::record::object::definition::command::CommandRecord;
use keybind_application::game::record::object::definition::unit::UnitRecord;
use keybind_application::game::record::object::definition::upgrade::UpgradeRecord;
use keybind_application::identity::ObjectIdentity;
use unit::UnitTranslation;
use warcraft_application::catalog::Catalog;
use warcraft_application::catalog::record::object;
use warcraft_application::catalog::record::object::definition;
use warcraft_application::catalog::record::object::definition::{command, upgrade};
use warcraft_application::identity;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub(crate) struct ObjectTranslation<'catalog> {
    catalog: &'catalog Catalog,
    object_record: object::ObjectRecord<'static>,
}

impl Layer for ObjectTranslation<'_> {
    type Layer = InfrastructureLayer;
}

impl AntiCorruptionLayer for ObjectTranslation<'_> {}

impl<'catalog> From<(&'catalog Catalog, object::ObjectRecord<'static>)>
    for ObjectTranslation<'catalog>
{
    fn from((catalog, object_record): (&'catalog Catalog, object::ObjectRecord<'static>)) -> Self {
        Self {
            catalog,
            object_record,
        }
    }
}

impl ObjectTranslation<'_> {
    fn translate_command(command: command::CommandRecord) -> CommandRecord {
        let command::CommandRecord {
            default_button_position,
            tip,
            ubertip,
        } = command;
        CommandRecord {
            default_button_position: CoordinateTranslation::translate_position(
                default_button_position,
            ),
            tip,
            ubertip,
        }
    }

    fn translate_definition(
        catalog: &Catalog,
        object_identity: identity::ObjectIdentity,
        definition_record: definition::DefinitionRecord<'static>,
    ) -> DefinitionRecord {
        match definition_record {
            definition::DefinitionRecord::Unit { unit } => {
                let translation = UnitTranslation::from((catalog, object_identity, *unit));
                let unit = UnitRecord::from(translation);
                DefinitionRecord::Unit { unit }
            }
            definition::DefinitionRecord::Ability { ability } => {
                let translation = AbilityTranslation::from((catalog, object_identity, *ability));
                let ability = Box::new(AbilityRecord::from(translation));
                DefinitionRecord::Ability { ability }
            }
            definition::DefinitionRecord::Upgrade { upgrade } => {
                let upgrade::UpgradeRecord { maximum_level } = upgrade;
                let upgrade = UpgradeRecord { maximum_level };
                DefinitionRecord::Upgrade { upgrade }
            }
            definition::DefinitionRecord::Item { .. } => DefinitionRecord::Item,
            definition::DefinitionRecord::Command { command } => {
                let command = Self::translate_command(command);
                DefinitionRecord::Command { command }
            }
        }
    }
}

impl From<ObjectTranslation<'_>> for ObjectRecord {
    fn from(translation: ObjectTranslation<'_>) -> Self {
        let ObjectTranslation {
            catalog,
            object_record,
        } = translation;
        let object::ObjectRecord {
            identity,
            names,
            icons,
            race: _,
            default_button_position,
            default_research_button_position,
            tip_levels,
            ubertip_levels,
            off_tip,
            off_ubertip,
            definition,
        } = object_record;
        let object_identity = identity::ObjectIdentity::from(identity);
        Self {
            identity: ObjectIdentity::from(identity),
            names,
            icons,
            default_button_position: CoordinateTranslation::translate_position(
                default_button_position,
            ),
            default_research_button_position: CoordinateTranslation::translate_position(
                default_research_button_position,
            ),
            tip_levels,
            ubertip_levels,
            off_tip,
            off_ubertip,
            definition: ObjectTranslation::translate_definition(
                catalog,
                object_identity,
                definition,
            ),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use warcraft_application::catalog::record::object::definition::ability;
    use warcraft_application::catalog::record::object::definition::item;
    use warcraft_application::catalog::record::object::definition::unit;

    mod fixture {
        use super::*;

        pub(super) fn object_record_factory(
            definition: definition::DefinitionRecord<'static>,
        ) -> ObjectRecord {
            let catalog = Catalog::default();
            let object_record = object::ObjectRecord {
                identity: "hfoo",
                names: vec![String::from("Footman")],
                tip_levels: vec![String::from("Train Footman")],
                default_button_position: "1,2".parse().ok(),
                definition,
                ..object::ObjectRecord::default()
            };
            ObjectRecord::from(ObjectTranslation::from((&catalog, object_record)))
        }
    }

    #[test]
    fn every_definition_has_its_counterpart() {
        let command = command::CommandRecord {
            tip: Some(String::from("Stop")),
            ..command::CommandRecord::default()
        };
        let definitions = [
            definition::DefinitionRecord::Unit {
                unit: Box::new(unit::UnitRecord::default()),
            },
            definition::DefinitionRecord::Ability {
                ability: Box::new(ability::AbilityRecord::default()),
            },
            definition::DefinitionRecord::Upgrade {
                upgrade: upgrade::UpgradeRecord { maximum_level: 3 },
            },
            definition::DefinitionRecord::Item {
                item: item::ItemRecord::default(),
            },
            definition::DefinitionRecord::Command { command },
        ];

        let object_records = definitions.map(fixture::object_record_factory);

        let expectation = [
            DefinitionRecord::Unit {
                unit: UnitRecord::default(),
            },
            DefinitionRecord::Ability {
                ability: Box::new(AbilityRecord::default()),
            },
            DefinitionRecord::Upgrade {
                upgrade: UpgradeRecord { maximum_level: 3 },
            },
            DefinitionRecord::Item,
            DefinitionRecord::Command {
                command: CommandRecord {
                    tip: Some(String::from("Stop")),
                    ..CommandRecord::default()
                },
            },
        ];
        let definition_records = object_records.map(|object_record| object_record.definition);
        assert_eq!(definition_records, expectation);
    }

    #[test]
    fn an_object_retains_its_texts_and_its_position() {
        let item = item::ItemRecord::default();

        let object_record = fixture::object_record_factory(definition::DefinitionRecord::Item {
            item,
        });

        assert_eq!(object_record.identity, ObjectIdentity::new("hfoo"));
        assert_eq!(object_record.names, ["Footman"]);
        assert_eq!(object_record.tip_levels, ["Train Footman"]);
        assert_eq!(object_record.default_button_position, "1,2".parse().ok());
        assert_eq!(object_record.default_research_button_position, None);
    }
}
