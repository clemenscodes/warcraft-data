use crate::translation::GameTranslation;
use domain_driven_design_application::anti_corruption_layer::AntiCorruptionLayer;
use domain_driven_design_application::layer::{InfrastructureLayer, Layer};
use keybind_application::game::record::object::definition::unit::{UnitKind, UnitRecord};
use keybind_application::identity::ObjectIdentity;
use warcraft_application::catalog::Catalog;
use warcraft_application::catalog::record::object::definition::unit;
use warcraft_application::identity;
use warcraft_application::unit::{UnitDefinition, UnitKind as CatalogKind};

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub(crate) struct UnitTranslation<'catalog> {
    catalog: &'catalog Catalog,
    object_identity: identity::ObjectIdentity,
    unit_record: unit::UnitRecord<'static>,
}

impl Layer for UnitTranslation<'_> {
    type Layer = InfrastructureLayer;
}

impl AntiCorruptionLayer for UnitTranslation<'_> {}

impl<'catalog>
    From<(
        &'catalog Catalog,
        identity::ObjectIdentity,
        unit::UnitRecord<'static>,
    )> for UnitTranslation<'catalog>
{
    fn from(
        (catalog, object_identity, unit_record): (
            &'catalog Catalog,
            identity::ObjectIdentity,
            unit::UnitRecord<'static>,
        ),
    ) -> Self {
        Self {
            catalog,
            object_identity,
            unit_record,
        }
    }
}

impl UnitTranslation<'_> {
    fn translate_kind(kind: CatalogKind) -> UnitKind {
        match kind {
            CatalogKind::Soldier => UnitKind::Soldier,
            CatalogKind::Worker => UnitKind::Worker,
            CatalogKind::Hero => UnitKind::Hero,
            CatalogKind::Structure => UnitKind::Structure,
        }
    }
}

impl From<UnitTranslation<'_>> for UnitRecord {
    fn from(translation: UnitTranslation<'_>) -> Self {
        let UnitTranslation {
            catalog,
            object_identity,
            unit_record,
        } = translation;
        let unit::UnitRecord {
            kind,
            construction_time: _,
            level: _,
            gold_cost: _,
            abilities,
            hero_abilities,
            researches,
            structures,
            trained_units,
            sold_items,
            sold_units,
            mode: _,
            editor_presence: _,
            editor_visibility: _,
            specialty: _,
            combat: _,
            hero_attributes: _,
        } = unit_record;
        let definition = catalog.maybe_unit(object_identity);
        let effective_kind = definition
            .as_ref()
            .map(UnitDefinition::resolve_effective_kind);
        let resolve_identities = |texts: Vec<&'static str>| {
            let identities = texts.into_iter().map(ObjectIdentity::from);
            identities.collect()
        };
        let commands = catalog.command_card(object_identity);
        Self {
            kind: UnitTranslation::translate_kind(effective_kind.unwrap_or(kind)),
            abilities: resolve_identities(abilities),
            hero_abilities: resolve_identities(hero_abilities),
            researches: resolve_identities(researches),
            structures: resolve_identities(structures),
            trained_units: resolve_identities(trained_units),
            sold_items: resolve_identities(sold_items),
            sold_units: resolve_identities(sold_units),
            commands: GameTranslation::translate_identities(commands),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use warcraft_application::catalog::record::CatalogRecord;
    use warcraft_application::catalog::record::object;
    use warcraft_application::catalog::record::object::definition::DefinitionRecord;
    use warcraft_application::catalog::record::object::definition::command::CommandRecord;

    mod fixture {
        use super::*;

        pub(super) fn catalog_factory(unit_record: unit::UnitRecord<'static>) -> Catalog {
            let unit = Box::new(unit_record);
            let command = CommandRecord::default();
            let definitions = [
                ("hfoo", DefinitionRecord::Unit { unit }),
                ("CmdMove", DefinitionRecord::Command { command }),
            ];
            let objects = definitions.map(|(identity, definition)| object::ObjectRecord {
                identity,
                definition,
                ..object::ObjectRecord::default()
            });
            Catalog::from(CatalogRecord {
                objects: Vec::from(objects),
                ..CatalogRecord::default()
            })
        }
    }

    #[test]
    fn every_kind_has_its_counterpart() {
        let kinds = [
            CatalogKind::Soldier,
            CatalogKind::Worker,
            CatalogKind::Hero,
            CatalogKind::Structure,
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
    fn a_unit_has_the_commands_the_catalog_answers() {
        let unit_record = unit::UnitRecord {
            abilities: vec!["Adef"],
            trained_units: vec!["hpea"],
            ..unit::UnitRecord::default()
        };
        let catalog = fixture::catalog_factory(unit_record.clone());
        let object_identity = identity::ObjectIdentity::new("hfoo");

        let translation = UnitTranslation::from((&catalog, object_identity, unit_record));

        let unit_record = UnitRecord::from(translation);
        assert_eq!(unit_record.kind, UnitKind::Soldier);
        assert_eq!(unit_record.abilities, [ObjectIdentity::new("Adef")]);
        assert_eq!(unit_record.trained_units, [ObjectIdentity::new("hpea")]);
        assert!(
            unit_record
                .commands
                .contains(&ObjectIdentity::new("CmdMove"))
        );
    }
}
