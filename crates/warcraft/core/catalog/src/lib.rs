#![no_std]

extern crate alloc;

mod ability;
mod blueprint;
mod command_card;
mod content;
mod name_text;
mod object_index;
mod structure_rank;
mod tier;
mod variant;

use alloc::sync::Arc;
pub use blueprint::CatalogBlueprint;
use command_card::CommandCard;
use content::CatalogContent;
use domain_driven_design_application::entity::Entity;
use domain_driven_design_application::layer::{DomainLayer, Layer};
use domain_driven_design_application::value_object::ValueObject;
pub use tier::UnitTiers;
use warcraft_core_ability::AbilityDefinition;
use warcraft_core_balance::GameplayConstants;
use warcraft_core_identity::ObjectIdentity;
use warcraft_core_object::Object;
use warcraft_core_quantity::Chance;
use warcraft_core_unit::UnitDefinition;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct Catalog {
    content: Arc<CatalogContent>,
}

impl Layer for Catalog {
    type Layer = DomainLayer;
}

impl ValueObject for Catalog {}

impl From<CatalogBlueprint> for Catalog {
    fn from(blueprint: CatalogBlueprint) -> Self {
        let content = CatalogContent::from(blueprint);
        Self {
            content: Arc::new(content),
        }
    }
}

impl Default for Catalog {
    fn default() -> Self {
        let blueprint = CatalogBlueprint::default();
        Self::from(blueprint)
    }
}

impl Catalog {
    pub fn objects(&self) -> &[Object] {
        self.content.object_index().objects()
    }

    pub fn gameplay_constants(&self) -> &GameplayConstants {
        self.content.gameplay_constants()
    }

    pub fn maybe_identity(&self, text: &str) -> Option<ObjectIdentity> {
        let object = self.content.object_index().maybe_text_object(text);
        object.map(|object| *object.identity())
    }

    pub fn maybe_object(&self, identity: ObjectIdentity) -> Option<&Object> {
        self.content.object_index().maybe_object(identity)
    }

    pub fn maybe_unit(&self, identity: ObjectIdentity) -> Option<&UnitDefinition> {
        self.content.object_index().maybe_unit(identity)
    }

    fn maybe_ability(&self, identity: ObjectIdentity) -> Option<&AbilityDefinition> {
        self.content.object_index().maybe_ability(identity)
    }

    pub fn unit_variants(&self, unit: ObjectIdentity) -> &[ObjectIdentity] {
        self.content.variant_index().units(unit)
    }

    pub fn canonical_unit(&self, unit: ObjectIdentity) -> ObjectIdentity {
        self.unit_variants(unit).last().copied().unwrap_or(unit)
    }

    pub fn command_card(&self, unit: ObjectIdentity) -> &[ObjectIdentity] {
        let command_card = self.content.command_cards().get(&unit);
        command_card.map_or(&[], CommandCard::commands)
    }

    pub fn resolve_evasion_chance(&self, unit: ObjectIdentity) -> Chance {
        let definition = self.maybe_unit(unit);
        let abilities = definition.into_iter().flat_map(|definition| {
            let abilities = definition.abilities().iter();
            abilities.chain(definition.hero_abilities())
        });
        let evasion_chances = abilities
            .filter_map(|ability| self.maybe_ability(*ability))
            .flat_map(AbilityDefinition::evasion_chances);
        evasion_chances.max().unwrap_or_default()
    }

    pub fn is_sold_unit(&self, unit: ObjectIdentity) -> bool {
        self.content.sold_units().contains(&unit)
    }

    pub fn maybe_structure_rank(&self, structure: ObjectIdentity) -> Option<u32> {
        self.content.structure_ranks().maybe_rank(structure)
    }

    pub fn maybe_ability_text(&self, unit: ObjectIdentity) -> Option<&str> {
        self.content.ability_texts().maybe_text(unit)
    }

    pub fn maybe_name_text(&self, unit: ObjectIdentity) -> Option<&str> {
        self.content.name_texts().maybe_text(unit)
    }

    pub fn ability_counterparts(&self, ability: ObjectIdentity) -> &[ObjectIdentity] {
        self.content.counterpart_index().counterparts(ability)
    }

    pub fn ability_units(&self, ability: ObjectIdentity) -> &[ObjectIdentity] {
        self.content.ability_units().units(ability)
    }

    pub fn mobile_commands(&self) -> &[ObjectIdentity] {
        self.content.mobile_commands()
    }
}

#[cfg(any(test, feature = "fixture"))]
pub mod tests {
    #[cfg(test)]
    use super::*;
    #[cfg(test)]
    use crate::blueprint::tests::fixture::catalog_blueprint_factory;
    #[cfg(test)]
    use alloc::vec::Vec;

    pub mod fixture {
        use crate::Catalog;
        use crate::blueprint::tests::fixture::catalog_blueprint_factory;

        pub fn catalog_factory() -> Catalog {
            let blueprint = catalog_blueprint_factory();
            Catalog::from(blueprint)
        }
    }
    #[test]
    fn a_text_resolves_to_the_identity_of_its_object_in_every_case() {
        let catalog = fixture::catalog_factory();

        let identity = catalog.maybe_identity("HPEA");

        assert_eq!(identity, Some(ObjectIdentity::new("hpea")));
        assert_eq!(catalog.maybe_identity("this-is-no-identity"), None);
    }

    #[test]
    fn an_identity_reaches_its_object_and_the_definition_of_its_kind() {
        let catalog = fixture::catalog_factory();
        let unit = ObjectIdentity::new("hpea");
        let ability = ObjectIdentity::new("AHhb");

        let object = catalog.maybe_object(unit);

        assert!(object.is_some_and(|object| object.names() == ["Peasant"]));
        assert!(catalog.maybe_unit(unit).is_some());
        assert!(catalog.maybe_ability(unit).is_none());
        assert!(catalog.maybe_unit(ability).is_none());
        assert!(catalog.maybe_ability(ability).is_some());
    }

    #[test]
    fn an_unknown_identity_has_no_object() {
        let catalog = Catalog::default();
        let unit = ObjectIdentity::new("hpea");

        let object = catalog.maybe_object(unit);

        assert_eq!(object, None);
        assert_eq!(catalog.maybe_unit(unit), None);
        assert_eq!(catalog.maybe_ability(unit), None);
    }

    #[test]
    fn a_catalog_contains_the_objects_and_the_constants_of_its_blueprint() {
        let blueprint = catalog_blueprint_factory();

        let catalog = Catalog::from(blueprint.clone());

        assert_eq!(catalog.objects().len(), blueprint.objects.len());
        assert_eq!(*catalog.gameplay_constants(), blueprint.gameplay_constants);
    }

    #[test]
    fn a_clone_is_equal_and_shares_its_content() {
        let catalog = fixture::catalog_factory();

        let clone = catalog.clone();

        assert_eq!(clone, catalog);
        assert_ne!(clone, Catalog::default());
        assert!(Arc::ptr_eq(&clone.content, &catalog.content));
    }

    #[test]
    fn tiers_and_swaps_lead_to_the_strongest_unit() {
        let catalog = fixture::catalog_factory();
        let units = [
            "osw1", "nqb3", "osp1", "ucs1", "ucsB", "ncg1", "ohun", "hmtt",
        ]
        .map(ObjectIdentity::new);

        let canonical_units = units.map(|unit| catalog.canonical_unit(unit).text());

        let expectation = [
            "osw3", "nqb4", "osp4", "ucs3", "ucsC", "ncgb", "otbk", "hrtt",
        ];
        assert_eq!(canonical_units, expectation);
    }

    #[test]
    fn the_variants_of_a_unit_are_in_the_order_of_their_strength() {
        let catalog = fixture::catalog_factory();
        let units = ["osw1", "nqb1", "osp1", "ucs2", "ucsB", "ncg1"].map(ObjectIdentity::new);

        let unit_variants = units.map(|unit| catalog.unit_variants(unit).to_vec());

        let expectation = [
            &["osw1", "osw2", "osw3"][..],
            &["nqb1", "nqb2", "nqb3", "nqb4"],
            &["osp1", "osp2", "osp3", "osp4"],
            &["ucs1", "ucs2", "ucs3"],
            &["ucsB", "ucsC"],
            &["ncg1", "ncg2", "ncg3", "ncgb"],
        ];
        let expectation = expectation.map(|texts| {
            let units = texts.iter().copied().map(ObjectIdentity::new);
            units.collect::<Vec<ObjectIdentity>>()
        });
        assert_eq!(unit_variants, expectation);
    }

    #[test]
    fn the_heroes_of_a_name_lead_to_the_trained_hero() {
        let catalog = fixture::catalog_factory();
        let units = ["Nal2", "Nal3", "Nalm", "Nrob", "Huth", "Nalc"].map(ObjectIdentity::new);

        let canonical_units = units.map(|hero| catalog.canonical_unit(hero).text());

        let expectation = ["Nalc", "Nalc", "Nalc", "Ntin", "Hpal", "Nalc"];
        assert_eq!(canonical_units, expectation);
    }

    #[test]
    fn a_unit_alone_is_its_own_canonical_unit() {
        let catalog = fixture::catalog_factory();
        let unit = ObjectIdentity::new("hfoo");
        let upgrades = ["Rguv", "Reuv"].map(ObjectIdentity::new);

        let canonical_unit = catalog.canonical_unit(unit);

        assert_eq!(canonical_unit, unit);
        assert!(catalog.unit_variants(unit).is_empty());
        assert!(
            upgrades
                .iter()
                .all(|upgrade| catalog.unit_variants(*upgrade).is_empty())
        );
    }

    #[test]
    fn artillery_alone_attacks_the_ground() {
        let catalog = fixture::catalog_factory();
        let command = ObjectIdentity::new("CmdAttackGround");
        let units = ["hmtm", "ocat", "hfoo", "hctw", "AHhb"].map(ObjectIdentity::new);

        let ground_attacks = units.map(|unit| catalog.command_card(unit).contains(&command));

        assert_eq!(ground_attacks, [true, true, false, false, false]);
    }

    #[test]
    fn the_strongest_evasion_of_a_unit_wins() {
        let catalog = fixture::catalog_factory();
        let units = ["Edem", "hfoo", "AHhb"].map(ObjectIdentity::new);

        let evasion_chances = units.map(|unit| catalog.resolve_evasion_chance(unit));

        assert!(!evasion_chances[0].is_zero());
        assert_eq!(evasion_chances[1..], [Chance::default(), Chance::default()]);
    }

    #[test]
    fn the_commands_of_every_unit_are_known_to_the_catalog() {
        let catalog = fixture::catalog_factory();
        let commands = ["CmdAttack", "CmdMove", "CmdStop", "CmdHoldPos", "CmdPatrol"];

        let mobile_commands = catalog.mobile_commands();

        assert_eq!(mobile_commands, commands.map(ObjectIdentity::new));
        assert!(Catalog::default().mobile_commands().is_empty());
    }

    #[test]
    fn the_indexes_of_the_catalog_reach_units_and_abilities() {
        let catalog = fixture::catalog_factory();
        let [worker, sold_unit, unit] = ["hpea", "nogm", "uobs"].map(ObjectIdentity::new);
        let [structure, successor] = ["htow", "hkee"].map(ObjectIdentity::new);
        let [ability, counterpart] = ["Abu2", "Abu3"].map(ObjectIdentity::new);

        let structure_rank = catalog.maybe_structure_rank(structure);

        assert_eq!(
            catalog.maybe_structure_rank(successor),
            structure_rank.map(|rank| rank + 1)
        );
        assert_eq!(catalog.ability_counterparts(ability), [counterpart]);
        assert_eq!(
            catalog.ability_units(ability),
            ["ucs2", "ucsB"].map(ObjectIdentity::new)
        );
        assert!(catalog.maybe_ability_text(worker).is_some());
        assert_eq!(catalog.maybe_name_text(worker), Some("peasant"));
        assert!(catalog.is_sold_unit(sold_unit));
        assert!(!catalog.is_sold_unit(unit));
    }
}
