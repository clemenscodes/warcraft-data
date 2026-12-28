pub mod destination;
pub mod record;
pub mod source;

use crate::balance::GameplayConstants;
use crate::identity::ObjectIdentity;
use crate::object::Object;
use crate::quantity::Chance;
use crate::unit::UnitDefinition;
use domain_driven_design_application::layer::{ApplicationLayer, Layer};
use record::CatalogRecord;
use warcraft_core_catalog::CatalogBlueprint;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Default)]
pub struct Catalog {
    content: warcraft_core_catalog::Catalog,
}

impl Layer for Catalog {
    type Layer = ApplicationLayer;
}

impl From<CatalogRecord<'static>> for Catalog {
    fn from(record: CatalogRecord<'static>) -> Self {
        let blueprint = CatalogBlueprint::from(record);
        let content = warcraft_core_catalog::Catalog::from(blueprint);
        Self { content }
    }
}

impl Catalog {
    pub fn objects(&self) -> impl Iterator<Item = Object<'_>> {
        self.content.objects().iter().map(Object::from)
    }

    pub fn maybe_identity(&self, text: &str) -> Option<ObjectIdentity> {
        self.content.maybe_identity(text).map(ObjectIdentity::from)
    }

    pub fn maybe_object(&self, identity: ObjectIdentity) -> Option<Object<'_>> {
        let object_identity = warcraft_core_identity::ObjectIdentity::from(identity);
        self.content.maybe_object(object_identity).map(Object::from)
    }

    pub fn maybe_unit(&self, identity: ObjectIdentity) -> Option<UnitDefinition<'_>> {
        let object = self.maybe_object(identity);
        object.and_then(|object| object.definition().maybe_unit())
    }

    pub fn gameplay_constants(&self) -> GameplayConstants {
        GameplayConstants::from(*self.content.gameplay_constants())
    }

    pub fn resolve_evasion_chance(&self, unit: ObjectIdentity) -> Chance {
        let unit_identity = warcraft_core_identity::ObjectIdentity::from(unit);
        Chance::from(self.content.resolve_evasion_chance(unit_identity))
    }

    pub fn command_card(&self, unit: ObjectIdentity) -> impl Iterator<Item = ObjectIdentity> {
        let unit_identity = warcraft_core_identity::ObjectIdentity::from(unit);
        ObjectIdentity::resolve_identities(self.content.command_card(unit_identity))
    }

    pub fn ability_counterparts(
        &self,
        ability: ObjectIdentity,
    ) -> impl Iterator<Item = ObjectIdentity> {
        let ability_identity = warcraft_core_identity::ObjectIdentity::from(ability);
        ObjectIdentity::resolve_identities(self.content.ability_counterparts(ability_identity))
    }

    pub fn mobile_commands(&self) -> impl Iterator<Item = ObjectIdentity> {
        ObjectIdentity::resolve_identities(self.content.mobile_commands())
    }

    pub(crate) fn canonical_unit(&self, unit: ObjectIdentity) -> ObjectIdentity {
        let unit_identity = warcraft_core_identity::ObjectIdentity::from(unit);
        ObjectIdentity::from(self.content.canonical_unit(unit_identity))
    }

    pub(crate) fn unit_variants(
        &self,
        unit: ObjectIdentity,
    ) -> impl Iterator<Item = ObjectIdentity> {
        let unit_identity = warcraft_core_identity::ObjectIdentity::from(unit);
        ObjectIdentity::resolve_identities(self.content.unit_variants(unit_identity))
    }

    pub(crate) fn ability_units(
        &self,
        ability: ObjectIdentity,
    ) -> impl Iterator<Item = ObjectIdentity> {
        let ability_identity = warcraft_core_identity::ObjectIdentity::from(ability);
        ObjectIdentity::resolve_identities(self.content.ability_units(ability_identity))
    }

    pub(crate) fn is_sold_unit(&self, unit: ObjectIdentity) -> bool {
        let unit_identity = warcraft_core_identity::ObjectIdentity::from(unit);
        self.content.is_sold_unit(unit_identity)
    }

    pub(crate) fn maybe_structure_rank(&self, structure: ObjectIdentity) -> Option<u32> {
        let structure_identity = warcraft_core_identity::ObjectIdentity::from(structure);
        self.content.maybe_structure_rank(structure_identity)
    }

    pub(crate) fn maybe_ability_text(&self, unit: ObjectIdentity) -> Option<&str> {
        let unit_identity = warcraft_core_identity::ObjectIdentity::from(unit);
        self.content.maybe_ability_text(unit_identity)
    }

    pub(crate) fn maybe_name_text(&self, unit: ObjectIdentity) -> Option<&str> {
        let unit_identity = warcraft_core_identity::ObjectIdentity::from(unit);
        self.content.maybe_name_text(unit_identity)
    }
}

#[cfg(test)]
pub(crate) mod tests {
    use super::*;
    use record::object::ObjectRecord;
    use record::unit_swap::UnitSwapRecord;
    use std::collections::BTreeSet;

    pub(crate) mod fixture {
        use crate::catalog::Catalog;

        pub(crate) fn catalog_factory() -> Catalog {
            let content = warcraft_core_catalog::tests::fixture::catalog_factory();
            Catalog { content }
        }
    }

    #[test]
    fn a_catalog_contains_what_its_record_states() {
        let objects = ["hwat", "hwt2", "hmtt", "hrtt"].map(|identity| ObjectRecord {
            identity,
            ..ObjectRecord::default()
        });
        let unit_swap = UnitSwapRecord {
            former_unit: "hmtt",
            replacement_unit: "hrtt",
        };
        let record = CatalogRecord {
            objects: Vec::from(objects),
            unit_tiers: vec![vec!["hwat", "hwt2"]],
            unit_swaps: vec![unit_swap],
            ..CatalogRecord::default()
        };

        let catalog = Catalog::from(record);

        let texts: BTreeSet<&str> = catalog
            .objects()
            .map(|object| object.identity().text())
            .collect();
        let variants = catalog.unit_variants(ObjectIdentity::new("hwt2"));
        let canonical_units = ["hwat", "hmtt"]
            .map(|text| catalog.canonical_unit(ObjectIdentity::new(text)));
        assert_eq!(catalog.objects().count(), 4);
        assert_eq!(texts, BTreeSet::from(["hwat", "hwt2", "hmtt", "hrtt"]));
        assert!(variants.eq(["hwat", "hwt2"].map(ObjectIdentity::new)));
        assert_eq!(canonical_units, ["hwt2", "hrtt"].map(ObjectIdentity::new));
    }

    #[test]
    fn an_object_is_read_by_its_text_and_by_its_identity() {
        let catalog = fixture::catalog_factory();

        let identity = catalog.maybe_identity("HPEA").unwrap();

        assert_eq!(identity, ObjectIdentity::new("hpea"));
        assert_eq!(catalog.maybe_object(identity).unwrap().names(), ["Peasant"]);
        assert_eq!(catalog.maybe_unit(identity).unwrap().level(), 1);
        assert_eq!(catalog.maybe_identity("none"), None);
        assert_eq!(catalog.maybe_unit(ObjectIdentity::new("AHtb")), None);
    }
    #[test]
    fn a_unit_has_its_commands_and_an_ability_its_counterparts() {
        let catalog = fixture::catalog_factory();
        let [unit, ability, counterpart] = ["hmtm", "Abu2", "Abu3"].map(ObjectIdentity::new);

        let mut commands = catalog.command_card(unit);

        assert!(commands.any(|command| command == ObjectIdentity::new("CmdAttackGround")));
        assert!(catalog.ability_counterparts(ability).eq([counterpart]));
    }

    #[test]
    fn the_commands_of_every_mobile_unit_are_in_their_order() {
        let catalog = fixture::catalog_factory();

        let commands: Vec<ObjectIdentity> = catalog.mobile_commands().collect();

        let first_commands = ["CmdAttack", "CmdMove", "CmdStop"].map(ObjectIdentity::new);
        assert!(commands.starts_with(&first_commands));
        assert_eq!(commands.last(), Some(&ObjectIdentity::new("CmdPatrol")));
    }
}
