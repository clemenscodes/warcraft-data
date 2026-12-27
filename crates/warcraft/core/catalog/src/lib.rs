mod ability;
mod blueprint;
mod command_card;
mod content;
mod element_index;
mod mirror;
mod name_text;
mod object_index;
mod structure_rank;
mod tier;
mod unit_ability;
mod variant;

pub use blueprint::CatalogBlueprint;
use command_card::CommandCard;
use content::CatalogContent;
use domain_driven_design_core::entity::Entity;
use domain_driven_design_core::layer::{DomainLayer, Layer};
use domain_driven_design_core::value_object::ValueObject;
pub use mirror::{CommandMirror, MorphMirror};
use std::sync::Arc;
pub use tier::UnitTiers;
pub use unit_ability::UnitAbility;
use warcraft_core_ability::{AbilityDefinition, TalentVariant};
use warcraft_core_balance::GameplayConstants;
use warcraft_core_hotkey::{SectionHotkeys, SystemHotkey};
use warcraft_core_identity::ObjectIdentity;
use warcraft_core_object::Object;
use warcraft_core_quantity::Chance;
use warcraft_core_unit::{UnitDefinition, UnitKind};
use warcraft_core_upgrade::UnitSwap;

pub const DEVOUR_ABILITY: ObjectIdentity = ObjectIdentity::new("Aeat");
pub const ROOT_ABILITIES: [ObjectIdentity; 2] = [
    ObjectIdentity::new("Aro1"),
    ObjectIdentity::new("Aro2"),
];

const ROOT_CODE: ObjectIdentity = ObjectIdentity::new("Aroo");
const ROOTED_CODES: [ObjectIdentity; 2] = [
    ObjectIdentity::new("Apit"),
    ObjectIdentity::new("Aall"),
];
const ROOTED_ABILITIES: [ObjectIdentity; 2] = [
    ObjectIdentity::new("Anei"),
    ObjectIdentity::new("Aent"),
];
const CANCEL_COMMAND: ObjectIdentity = ObjectIdentity::new("CmdCancel");
const SKILL_COMMAND: ObjectIdentity = ObjectIdentity::new("CmdSelectSkill");
const MILITIA: &str = "hmil";
const BURROW_PREFIX: &str = "burrowed ";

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

    pub fn default_hotkeys(&self) -> &[SectionHotkeys] {
        self.content.default_hotkeys().elements()
    }

    pub fn localized_hotkeys(&self) -> &[SectionHotkeys] {
        self.content.localized_hotkeys().elements()
    }

    pub fn system_hotkeys(&self) -> &[SystemHotkey] {
        self.content.system_hotkeys().elements()
    }

    pub fn talent_variants(&self) -> &[TalentVariant] {
        self.content.talent_variants().elements()
    }

    pub fn unit_tiers(&self) -> &[UnitTiers] {
        self.content.unit_tiers()
    }

    pub fn unit_swaps(&self) -> &[UnitSwap] {
        self.content.unit_swaps()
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

    pub fn maybe_ability(&self, identity: ObjectIdentity) -> Option<&AbilityDefinition> {
        self.content.object_index().maybe_ability(identity)
    }

    pub fn maybe_default_hotkeys(&self, section: &str) -> Option<&SectionHotkeys> {
        self.content.default_hotkeys().maybe_element(section)
    }

    pub fn maybe_localized_hotkeys(&self, section: &str) -> Option<&SectionHotkeys> {
        self.content.localized_hotkeys().maybe_element(section)
    }

    pub fn maybe_system_hotkey(&self, section: &str) -> Option<&SystemHotkey> {
        self.content.system_hotkeys().maybe_element(section)
    }

    pub fn maybe_talent_variant(&self, talent: &str) -> Option<&TalentVariant> {
        self.content.talent_variants().maybe_element(talent)
    }

    pub fn unit_identities(&self) -> &[ObjectIdentity] {
        self.content.unit_identities()
    }

    pub fn unit_variants(&self, unit: ObjectIdentity) -> &[ObjectIdentity] {
        self.content.variant_index().units(unit)
    }

    pub fn canonical_unit(&self, unit: ObjectIdentity) -> ObjectIdentity {
        self.unit_variants(unit).last().copied().unwrap_or(unit)
    }

    pub fn is_concealed_variant(&self, unit: ObjectIdentity) -> bool {
        self.canonical_unit(unit) != unit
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

    pub fn has_root_ability(&self, unit: ObjectIdentity) -> bool {
        let definition = self.maybe_unit(unit);
        let abilities = definition.map_or(&[][..], UnitDefinition::abilities);
        abilities
            .iter()
            .any(|ability| self.maybe_ability_code(*ability) == Some(ROOT_CODE))
    }

    pub fn is_burrowed_unit(&self, unit: ObjectIdentity) -> bool {
        let object = self.maybe_object(unit);
        let name = object.and_then(|object| object.names().first());
        let prefix = name.and_then(|name| name.get(..BURROW_PREFIX.len()));
        prefix.is_some_and(|prefix| prefix.eq_ignore_ascii_case(BURROW_PREFIX))
    }

    pub fn has_alternate_start(&self, unit: ObjectIdentity) -> bool {
        let is_militia = self.maybe_identity(MILITIA) == Some(unit);
        is_militia || self.has_root_ability(unit) || self.is_burrowed_unit(unit)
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

    pub fn is_unit_swap(&self, unit: ObjectIdentity, counterpart: ObjectIdentity) -> bool {
        let unit_swap = UnitSwap::from((unit, counterpart));
        let reverse_swap = UnitSwap::from((counterpart, unit));
        let unit_swaps = self.unit_swaps();
        unit_swaps.contains(&unit_swap) || unit_swaps.contains(&reverse_swap)
    }

    pub fn ability_counterparts(&self, ability: ObjectIdentity) -> &[ObjectIdentity] {
        self.content.counterpart_index().counterparts(ability)
    }

    pub fn ability_units(&self, ability: ObjectIdentity) -> &[ObjectIdentity] {
        self.content.ability_units().units(ability)
    }

    pub fn maybe_ability_code(&self, ability: ObjectIdentity) -> Option<ObjectIdentity> {
        let definition = self.maybe_ability(ability);
        definition.and_then(AbilityDefinition::maybe_code)
    }

    pub fn maybe_morph_unit(&self, ability: ObjectIdentity) -> Option<ObjectIdentity> {
        let definition = self.maybe_ability(ability);
        definition.and_then(AbilityDefinition::maybe_morph_unit)
    }

    pub fn maybe_off_icon(&self, ability: ObjectIdentity) -> Option<&str> {
        let definition = self.maybe_ability(ability);
        definition.and_then(|definition| definition.off_state().maybe_icon())
    }

    pub fn has_visible_icon(&self, identity: ObjectIdentity) -> bool {
        let object = self.maybe_object(identity);
        object.is_some_and(Object::has_visible_icon)
    }

    pub fn has_passive_icon(&self, identity: ObjectIdentity) -> bool {
        let object = self.maybe_object(identity);
        object.is_some_and(Object::has_passive_icon)
    }

    pub fn is_rooted_ability(&self, ability: ObjectIdentity) -> bool {
        let ability_code = self.maybe_ability_code(ability);
        let has_rooted_code = ability_code.is_some_and(|code| ROOTED_CODES.contains(&code));
        has_rooted_code || ROOTED_ABILITIES.contains(&ability)
    }

    pub fn has_alternate_state(&self, ability: ObjectIdentity) -> bool {
        let text = self.maybe_object(ability).map(Object::text);
        text.is_some_and(|text| text.maybe_off_tip().or(text.maybe_off_ubertip()).is_some())
    }

    pub fn has_alternate_unit(&self, ability: ObjectIdentity) -> bool {
        self.ability_units(ability).iter().any(|unit| {
            let definition = self.maybe_unit(*unit);
            let abilities = definition.map_or(&[][..], UnitDefinition::abilities);
            abilities.contains(&ability) && self.has_alternate_start(*unit)
        })
    }

    pub fn is_host_morph(&self, ability: ObjectIdentity, host_unit: ObjectIdentity) -> bool {
        let morph_unit = self.maybe_morph_unit(ability);
        morph_unit == Some(host_unit) && !self.has_alternate_state(ability)
    }

    pub fn mobile_commands(&self) -> &[ObjectIdentity] {
        self.content.mobile_commands()
    }

    pub fn maybe_cancel_command(&self) -> Option<ObjectIdentity> {
        self.content.object_index().maybe_command(CANCEL_COMMAND)
    }

    pub fn maybe_skill_command(&self) -> Option<ObjectIdentity> {
        self.content.object_index().maybe_command(SKILL_COMMAND)
    }

    pub fn maybe_structure_menu_command(&self, unit: ObjectIdentity) -> Option<ObjectIdentity> {
        let worker = self.maybe_unit(unit).filter(|definition| {
            let kind = definition.resolve_effective_kind();
            kind == UnitKind::Worker && !definition.structures().is_empty()
        });
        worker.and_then(|_| self.maybe_cancel_command())
    }
}

#[cfg(any(test, feature = "fixture"))]
pub mod tests {
    #[cfg(test)]
    use super::*;
    #[cfg(test)]
    use crate::blueprint::tests::fixture::catalog_blueprint_factory;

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
    fn a_catalog_returns_every_part_of_its_blueprint() {
        let blueprint = catalog_blueprint_factory();

        let catalog = Catalog::from(blueprint.clone());

        let blueprint_counterpart = CatalogBlueprint {
            objects: catalog.objects().to_vec(),
            default_hotkeys: catalog.default_hotkeys().to_vec(),
            localized_hotkeys: catalog.localized_hotkeys().to_vec(),
            system_hotkeys: catalog.system_hotkeys().to_vec(),
            talent_variants: catalog.talent_variants().to_vec(),
            unit_tiers: catalog.unit_tiers().to_vec(),
            unit_swaps: catalog.unit_swaps().to_vec(),
            gameplay_constants: *catalog.gameplay_constants(),
        };
        assert_eq!(catalog.objects().len(), blueprint.objects.len());
        assert_eq!(
            blueprint_counterpart.default_hotkeys,
            blueprint.default_hotkeys
        );
        assert_eq!(
            blueprint_counterpart.system_hotkeys,
            blueprint.system_hotkeys
        );
        assert_eq!(Catalog::from(blueprint_counterpart), catalog);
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
    fn a_section_reaches_its_hotkeys_in_every_case() {
        let catalog = fixture::catalog_factory();

        let default_hotkeys = catalog.maybe_default_hotkeys("ahHB");

        assert_eq!(
            default_hotkeys.and_then(SectionHotkeys::maybe_hotkey),
            Some("T")
        );
        assert!(catalog.maybe_localized_hotkeys("AHHB").is_some());
        assert!(catalog.maybe_system_hotkey("ITM1").is_some());
        assert!(catalog.maybe_talent_variant("ahH1").is_some());
        assert_eq!(catalog.maybe_default_hotkeys("itm1"), None);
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
        assert!(units.iter().all(|unit| catalog.is_concealed_variant(*unit)));
        let canonical_units = ["osw3", "otbk"].map(ObjectIdentity::new);
        assert!(
            !canonical_units
                .iter()
                .any(|unit| catalog.is_concealed_variant(*unit))
        );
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
        assert!(catalog.is_concealed_variant(units[0]));
        assert!(!catalog.is_concealed_variant(units[5]));
    }

    #[test]
    fn a_unit_alone_is_its_own_canonical_unit() {
        let catalog = fixture::catalog_factory();
        let unit = ObjectIdentity::new("hfoo");
        let upgrades = ["Rguv", "Reuv"].map(ObjectIdentity::new);

        let canonical_unit = catalog.canonical_unit(unit);

        assert_eq!(canonical_unit, unit);
        assert!(!catalog.is_concealed_variant(unit));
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

        let unit_flags = units.map(|unit| catalog.command_card(unit).contains(&command));

        assert_eq!(unit_flags, [true, true, false, false, false]);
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
    fn a_unit_with_a_root_ability_uproots() {
        let catalog = fixture::catalog_factory();
        let units = ["etol", "etrp", "hbar", "AHhb"].map(ObjectIdentity::new);

        let unit_flags = units.map(|unit| catalog.has_root_ability(unit));

        assert_eq!(unit_flags, [true, true, false, false]);
        let structures = ["nctl", "ncta", "ncte", "ncaw", "ncap"].map(ObjectIdentity::new);
        assert!(
            structures
                .iter()
                .all(|unit| catalog.has_root_ability(*unit))
        );
    }

    #[test]
    fn a_unit_starts_in_its_alternate_state_when_it_is_rooted_burrowed_or_militia() {
        let catalog = fixture::catalog_factory();
        let units = ["etol", "ucrm", "hmil", "ucry", "zzzz"].map(ObjectIdentity::new);

        let unit_flags = units.map(|unit| catalog.has_alternate_start(unit));

        assert_eq!(unit_flags, [true, true, true, false, false]);
        assert!(catalog.is_burrowed_unit(units[1]));
        assert!(!Catalog::default().has_alternate_start(units[2]));
    }

    #[test]
    fn an_ability_knows_whether_one_of_its_units_starts_in_the_alternate_state() {
        let catalog = fixture::catalog_factory();
        let abilities = ["Aro1", "Abur", "Amil", "Adef", "AHhb"].map(ObjectIdentity::new);

        let ability_flags = abilities.map(|ability| catalog.has_alternate_unit(ability));

        assert_eq!(ability_flags, [true, true, true, false, false]);
    }

    #[test]
    fn an_ability_with_an_off_text_has_an_alternate_state() {
        let catalog = fixture::catalog_factory();
        let abilities = ["Adef", "AHhb", "zzzz"].map(ObjectIdentity::new);

        let ability_flags = abilities.map(|ability| catalog.has_alternate_state(ability));

        assert_eq!(ability_flags, [true, false, false]);
    }

    #[test]
    fn an_ability_of_the_rooted_form_is_known_by_its_identity_or_its_code() {
        let catalog = fixture::catalog_factory();
        let abilities = ["Anei", "Aent", "Aall", "Apit", "AHbz"].map(ObjectIdentity::new);

        let ability_flags = abilities.map(|ability| catalog.is_rooted_ability(ability));

        assert_eq!(ability_flags, [true, true, true, true, false]);
    }

    #[test]
    fn a_swap_applies_in_both_directions() {
        let catalog = fixture::catalog_factory();
        let [former_unit, replacement_unit, soldier] = ["ohun", "otbk", "hfoo"]
            .map(ObjectIdentity::new);

        let unit_swap = catalog.is_unit_swap(former_unit, replacement_unit);

        assert!(unit_swap);
        assert!(catalog.is_unit_swap(replacement_unit, former_unit));
        assert!(!catalog.is_unit_swap(former_unit, soldier));
    }

    #[test]
    fn a_morph_into_its_host_without_an_alternate_state_has_no_slot_of_its_own() {
        let catalog = fixture::catalog_factory();
        let [ability, host_unit, unit] = ["Aave", "ubsp", "uobs"].map(ObjectIdentity::new);
        let [ability_counterpart, unit_counterpart] = ["Abur", "ucrm"].map(ObjectIdentity::new);

        let unit_flag = catalog.is_host_morph(ability, host_unit);

        assert!(unit_flag);
        assert!(!catalog.is_host_morph(ability, unit));
        assert!(!catalog.is_host_morph(ability_counterpart, unit_counterpart));
        assert_eq!(
            catalog.maybe_morph_unit(ability_counterpart),
            Some(unit_counterpart)
        );
    }

    #[test]
    fn an_ability_reaches_its_code_and_the_icon_of_its_off_state() {
        let catalog = fixture::catalog_factory();
        let [ability, unit] = ["Abur", "hfoo"].map(ObjectIdentity::new);

        let off_icon = catalog.maybe_off_icon(ability);

        assert_eq!(off_icon, Some("commandbuttons/btncryptfiendunburrow.blp"));
        assert_eq!(catalog.maybe_ability_code(ability), Some(ability));
        assert_eq!(catalog.maybe_ability_code(unit), None);
        assert_eq!(catalog.maybe_off_icon(unit), None);
    }

    #[test]
    fn an_icon_is_visible_or_passive() {
        let catalog = fixture::catalog_factory();
        let identities = ["AHhb", "AHad", "Aall", "zzzz"].map(ObjectIdentity::new);

        let icon_flags = identities.map(|identity| catalog.has_visible_icon(identity));

        assert_eq!(icon_flags, [true, true, false, false]);
        assert!(catalog.has_passive_icon(identities[1]));
        assert!(
            ![0, 2, 3]
                .iter()
                .any(|index| catalog.has_passive_icon(identities[*index]))
        );
    }

    #[test]
    fn a_worker_that_builds_has_the_cancel_command_in_its_menu() {
        let catalog = fixture::catalog_factory();
        let units = ["hpea", "hfoo", "hbar", "hmil"].map(ObjectIdentity::new);

        let menu_commands = units.map(|unit| catalog.maybe_structure_menu_command(unit));

        assert_eq!(
            menu_commands,
            [catalog.maybe_cancel_command(), None, None, None]
        );
        assert!(catalog.maybe_cancel_command().is_some());
    }

    #[test]
    fn the_commands_of_every_unit_are_known_to_the_catalog() {
        let catalog = fixture::catalog_factory();
        let commands = ["CmdAttack", "CmdMove", "CmdStop", "CmdHoldPos", "CmdPatrol"];

        let mobile_commands = catalog.mobile_commands();

        assert_eq!(mobile_commands, commands.map(ObjectIdentity::new));
        assert!(catalog.maybe_skill_command().is_some());
        assert!(Catalog::default().mobile_commands().is_empty());
        assert_eq!(Catalog::default().maybe_skill_command(), None);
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
        assert!(catalog.unit_identities().contains(&worker));
        assert!(catalog.maybe_ability_text(worker).is_some());
        assert_eq!(catalog.maybe_name_text(worker), Some("peasant"));
        assert!(catalog.is_sold_unit(sold_unit));
        assert!(!catalog.is_sold_unit(unit));
    }

    #[test]
    fn the_root_abilities_and_devour_belong_to_an_ancient() {
        let catalog = fixture::catalog_factory();
        let structure = ObjectIdentity::new("etol");

        let abilities = catalog.maybe_unit(structure).map(UnitDefinition::abilities);

        let abilities = abilities.unwrap_or_default();
        assert!(abilities.contains(&DEVOUR_ABILITY));
        assert!(abilities.contains(&ROOT_ABILITIES[0]));
        assert!(catalog.maybe_ability(ROOT_ABILITIES[1]).is_some());
    }
}
