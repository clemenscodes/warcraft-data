use crate::identity::ObjectIdentity;
use crate::unit::{HeroAttributes, UnitCombat, UnitKind, UnitMode};
use domain_driven_design_application::layer::{ApplicationLayer, Layer};
use domain_driven_design_application::read_model::ReadModel;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Copy)]
pub struct UnitDefinition<'catalog> {
    unit: &'catalog warcraft_core_unit::UnitDefinition,
}

impl Layer for UnitDefinition<'_> {
    type Layer = ApplicationLayer;
}

impl ReadModel for UnitDefinition<'_> {}

impl<'catalog> From<&'catalog warcraft_core_unit::UnitDefinition> for UnitDefinition<'catalog> {
    fn from(unit: &'catalog warcraft_core_unit::UnitDefinition) -> Self {
        Self { unit }
    }
}

impl<'catalog> UnitDefinition<'catalog> {
    pub fn kind(&self) -> UnitKind {
        UnitKind::from(self.unit.kind())
    }

    pub fn construction_time(&self) -> u32 {
        self.unit.construction_time()
    }

    pub fn level(&self) -> u32 {
        self.unit.level()
    }

    pub fn gold_cost(&self) -> u32 {
        self.unit.gold_cost()
    }

    pub fn abilities(&self) -> impl Iterator<Item = ObjectIdentity> + use<'catalog> {
        ObjectIdentity::resolve_identities(self.unit.abilities())
    }

    pub fn hero_abilities(&self) -> impl Iterator<Item = ObjectIdentity> + use<'catalog> {
        ObjectIdentity::resolve_identities(self.unit.hero_abilities())
    }

    pub fn researches(&self) -> impl Iterator<Item = ObjectIdentity> + use<'catalog> {
        ObjectIdentity::resolve_identities(self.unit.researches())
    }

    pub fn structures(&self) -> impl Iterator<Item = ObjectIdentity> + use<'catalog> {
        ObjectIdentity::resolve_identities(self.unit.structures())
    }

    pub fn trained_units(&self) -> impl Iterator<Item = ObjectIdentity> + use<'catalog> {
        ObjectIdentity::resolve_identities(self.unit.trained_units())
    }

    pub fn sold_items(&self) -> impl Iterator<Item = ObjectIdentity> + use<'catalog> {
        ObjectIdentity::resolve_identities(self.unit.sold_items())
    }

    pub fn sold_units(&self) -> impl Iterator<Item = ObjectIdentity> + use<'catalog> {
        ObjectIdentity::resolve_identities(self.unit.sold_units())
    }

    pub fn mode(&self) -> UnitMode {
        UnitMode::from(self.unit.mode())
    }

    pub fn combat(&self) -> UnitCombat {
        UnitCombat::from(self.unit.combat())
    }

    pub fn maybe_hero_attributes(&self) -> Option<HeroAttributes> {
        self.unit.maybe_hero_attributes().map(HeroAttributes::from)
    }

    pub fn has_melee_visibility(&self) -> bool {
        self.unit.has_melee_visibility()
    }

    pub fn has_mode_visibility(&self, mode: UnitMode) -> bool {
        let unit_mode = warcraft_core_unit::UnitMode::from(mode);
        self.unit.has_mode_visibility(unit_mode)
    }

    pub fn resolve_effective_kind(&self) -> UnitKind {
        UnitKind::from(self.unit.resolve_effective_kind())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::catalog::record::object::definition::unit::UnitRecord;
    use crate::catalog::record::object::definition::unit::combat::CombatRecord;
    use crate::catalog::record::object::definition::unit::hero::HeroRecord;
    use crate::unit::UnitSpecialty;
    use crate::unit::editor::{EditorPresence, EditorVisibility};

    #[test]
    fn a_unit_reads_as_its_record_states() {
        let record = UnitRecord {
            kind: UnitKind::Worker,
            construction_time: 42,
            level: 2,
            gold_cost: 210,
            abilities: vec!["Aimp"],
            hero_abilities: vec!["AHbz"],
            researches: vec!["Rhme"],
            structures: vec!["htow"],
            trained_units: vec!["hpea"],
            sold_items: vec!["afac"],
            sold_units: vec!["ngsp"],
            mode: UnitMode::Campaign,
            editor_presence: EditorPresence::Absence,
            editor_visibility: EditorVisibility::Concealment,
            specialty: UnitSpecialty::Specialty,
            combat: CombatRecord {
                hit_points: 300,
                ..CombatRecord::default()
            },
            hero_attributes: Some(HeroRecord::default()),
        };
        let core_definition = warcraft_core_unit::UnitDefinition::from(record);

        let definition = UnitDefinition::from(&core_definition);

        assert_eq!(definition.kind(), UnitKind::Worker);
        assert_eq!(definition.construction_time(), 42);
        assert_eq!(definition.level(), 2);
        assert_eq!(definition.gold_cost(), 210);
        assert_eq!(definition.mode(), UnitMode::Campaign);
        assert_eq!(definition.combat().hit_points(), 300);
        assert_eq!(
            definition.maybe_hero_attributes(),
            Some(HeroAttributes::default())
        );
        assert_eq!(definition.resolve_effective_kind(), UnitKind::Soldier);
        assert!(definition.abilities().eq([ObjectIdentity::new("Aimp")]));
        assert!(
            definition
                .hero_abilities()
                .eq([ObjectIdentity::new("AHbz")])
        );
        assert!(definition.researches().eq([ObjectIdentity::new("Rhme")]));
        assert!(definition.structures().eq([ObjectIdentity::new("htow")]));
        assert!(definition.trained_units().eq([ObjectIdentity::new("hpea")]));
        assert!(definition.sold_items().eq([ObjectIdentity::new("afac")]));
        assert!(definition.sold_units().eq([ObjectIdentity::new("ngsp")]));
        assert!(!definition.has_melee_visibility());
        assert!(!definition.has_mode_visibility(UnitMode::Campaign));
    }
}
