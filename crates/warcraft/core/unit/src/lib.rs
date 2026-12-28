#![no_std]

extern crate alloc;

mod attack;
mod blueprint;
mod combat;
mod editor;
mod hero;
mod kind;
mod mana_pool;
mod mode;
mod primary_attribute;
mod regeneration_type;
mod specialty;
mod structure_attack;

pub use attack::{UnitAttack, UnitAttackBlueprint};
pub use blueprint::UnitBlueprint;
pub use combat::{UnitCombat, UnitCombatBlueprint};
use domain_driven_design_application::layer::{DomainLayer, Layer};
use domain_driven_design_application::value_object::ValueObject;
pub use editor::{EditorPresence, EditorVisibility};
pub use hero::{AttributeBase, AttributeGrowth, HeroAttributes};
pub use kind::UnitKind;
pub use mana_pool::ManaPool;
pub use mode::{UnitMode, UnitModeError};
pub use primary_attribute::PrimaryAttribute;
pub use regeneration_type::RegenerationType;
pub use specialty::UnitSpecialty;
pub use structure_attack::StructureAttack;
use warcraft_core_identity::ObjectIdentity;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Default)]
pub struct UnitDefinition {
    blueprint: UnitBlueprint,
}

impl Layer for UnitDefinition {
    type Layer = DomainLayer;
}

impl ValueObject for UnitDefinition {}

impl From<UnitBlueprint> for UnitDefinition {
    fn from(blueprint: UnitBlueprint) -> Self {
        Self { blueprint }
    }
}

impl UnitDefinition {
    pub fn kind(&self) -> UnitKind {
        self.blueprint.kind
    }

    pub fn construction_time(&self) -> u32 {
        self.blueprint.construction_time
    }

    pub fn level(&self) -> u32 {
        self.blueprint.level
    }

    pub fn gold_cost(&self) -> u32 {
        self.blueprint.gold_cost
    }

    pub fn abilities(&self) -> &[ObjectIdentity] {
        &self.blueprint.abilities
    }

    pub fn hero_abilities(&self) -> &[ObjectIdentity] {
        &self.blueprint.hero_abilities
    }

    pub fn researches(&self) -> &[ObjectIdentity] {
        &self.blueprint.researches
    }

    pub fn structures(&self) -> &[ObjectIdentity] {
        &self.blueprint.structures
    }

    pub fn trained_units(&self) -> &[ObjectIdentity] {
        &self.blueprint.trained_units
    }

    pub fn sold_items(&self) -> &[ObjectIdentity] {
        &self.blueprint.sold_items
    }

    pub fn sold_units(&self) -> &[ObjectIdentity] {
        &self.blueprint.sold_units
    }

    pub fn mode(&self) -> UnitMode {
        self.blueprint.mode
    }

    pub fn editor_presence(&self) -> EditorPresence {
        self.blueprint.editor_presence
    }

    pub fn editor_visibility(&self) -> EditorVisibility {
        self.blueprint.editor_visibility
    }

    pub fn specialty(&self) -> UnitSpecialty {
        self.blueprint.specialty
    }

    pub fn combat(&self) -> UnitCombat {
        self.blueprint.combat
    }

    pub fn maybe_hero_attributes(&self) -> Option<HeroAttributes> {
        self.blueprint.hero_attributes
    }

    pub fn has_melee_visibility(&self) -> bool {
        self.blueprint.editor_presence == EditorPresence::Presence
            && self.blueprint.mode == UnitMode::Melee
    }

    pub fn has_mode_visibility(&self, mode: UnitMode) -> bool {
        self.blueprint.editor_visibility == EditorVisibility::Visibility
            && self.blueprint.mode == mode
    }

    pub fn resolve_effective_kind(&self) -> UnitKind {
        match (self.blueprint.specialty, self.blueprint.kind) {
            (UnitSpecialty::Specialty, UnitKind::Worker) => UnitKind::Soldier,
            (UnitSpecialty::Specialty | UnitSpecialty::Standard, kind) => kind,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use alloc::vec;

    #[test]
    fn a_unit_contains_every_value_of_its_blueprint() {
        let combat = UnitCombat::from(UnitCombatBlueprint {
            hit_points: 420,
            ..UnitCombatBlueprint::default()
        });
        let hero_attributes = HeroAttributes::default();
        let blueprint = UnitBlueprint {
            kind: UnitKind::Hero,
            construction_time: 55,
            level: 5,
            gold_cost: 425,
            abilities: vec![ObjectIdentity::new("AInv")],
            hero_abilities: vec![ObjectIdentity::new("AHhb")],
            researches: vec![ObjectIdentity::new("Rhde")],
            structures: vec![ObjectIdentity::new("htow")],
            trained_units: vec![ObjectIdentity::new("hfoo")],
            sold_items: vec![ObjectIdentity::new("phea")],
            sold_units: vec![ObjectIdentity::new("nanm")],
            mode: UnitMode::Campaign,
            editor_presence: EditorPresence::Absence,
            editor_visibility: EditorVisibility::Concealment,
            specialty: UnitSpecialty::Specialty,
            combat,
            hero_attributes: Some(hero_attributes),
        };

        let unit = UnitDefinition::from(blueprint);

        assert_eq!(unit.kind(), UnitKind::Hero);
        assert_eq!(unit.construction_time(), 55);
        assert_eq!(unit.level(), 5);
        assert_eq!(unit.gold_cost(), 425);
        assert_eq!(unit.abilities(), [ObjectIdentity::new("AInv")]);
        assert_eq!(unit.hero_abilities(), [ObjectIdentity::new("AHhb")]);
        assert_eq!(unit.researches(), [ObjectIdentity::new("Rhde")]);
        assert_eq!(unit.structures(), [ObjectIdentity::new("htow")]);
        assert_eq!(unit.trained_units(), [ObjectIdentity::new("hfoo")]);
        assert_eq!(unit.sold_items(), [ObjectIdentity::new("phea")]);
        assert_eq!(unit.sold_units(), [ObjectIdentity::new("nanm")]);
        assert_eq!(unit.mode(), UnitMode::Campaign);
        assert_eq!(unit.editor_presence(), EditorPresence::Absence);
        assert_eq!(unit.editor_visibility(), EditorVisibility::Concealment);
        assert_eq!(unit.specialty(), UnitSpecialty::Specialty);
        assert_eq!(unit.combat(), combat);
        assert_eq!(unit.maybe_hero_attributes(), Some(hero_attributes));
    }

    #[test]
    fn a_default_unit_is_a_melee_unit_in_the_editor() {
        let unit = UnitDefinition::default();

        assert_eq!(unit.editor_presence(), EditorPresence::Presence);
        assert_eq!(unit.mode(), UnitMode::Melee);
    }

    #[test]
    fn only_a_melee_unit_in_the_editor_is_visible_in_melee() {
        let units = [
            (EditorPresence::Presence, UnitMode::Melee),
            (EditorPresence::Presence, UnitMode::Campaign),
            (EditorPresence::Absence, UnitMode::Melee),
        ]
        .map(|(editor_presence, mode)| {
            UnitDefinition::from(UnitBlueprint {
                editor_presence,
                mode,
                ..UnitBlueprint::default()
            })
        });

        let visibilities = units.map(|unit| unit.has_melee_visibility());

        assert_eq!(visibilities, [true, false, false]);
    }

    #[test]
    fn a_unit_is_visible_in_its_own_mode_unless_the_editor_conceals_it() {
        let units = [
            (EditorVisibility::Visibility, UnitMode::Melee),
            (EditorVisibility::Visibility, UnitMode::Campaign),
            (EditorVisibility::Concealment, UnitMode::Melee),
        ]
        .map(|(editor_visibility, mode)| {
            UnitDefinition::from(UnitBlueprint {
                editor_visibility,
                mode,
                ..UnitBlueprint::default()
            })
        });

        let visibilities = units.map(|unit| {
            [UnitMode::Melee, UnitMode::Campaign].map(|mode| unit.has_mode_visibility(mode))
        });

        assert_eq!(visibilities, [[true, false], [false, true], [false, false]]);
    }

    #[test]
    fn only_a_worker_with_a_specialty_has_the_commands_of_a_soldier() {
        let units = [
            (UnitSpecialty::Specialty, UnitKind::Worker),
            (UnitSpecialty::Standard, UnitKind::Worker),
            (UnitSpecialty::Specialty, UnitKind::Structure),
        ]
        .map(|(specialty, kind)| {
            UnitDefinition::from(UnitBlueprint {
                specialty,
                kind,
                ..UnitBlueprint::default()
            })
        });

        let kinds = units.map(|unit| unit.resolve_effective_kind());

        assert_eq!(
            kinds,
            [UnitKind::Soldier, UnitKind::Worker, UnitKind::Structure]
        );
    }
}
