use crate::combat::DefenseType;
use crate::unit::RegenerationType;
use domain_driven_design_application::layer::{ApplicationLayer, Layer};
use domain_driven_design_application::read_model::ReadModel;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Copy, Default)]
pub struct UnitCombat {
    combat: warcraft_core_unit::UnitCombat,
}

impl Layer for UnitCombat {
    type Layer = ApplicationLayer;
}

impl ReadModel for UnitCombat {}

impl UnitCombat {
    pub fn hit_points(&self) -> u32 {
        self.combat.hit_points()
    }

    pub fn regeneration_type(&self) -> RegenerationType {
        RegenerationType::from(self.combat.regeneration_type())
    }

    pub fn defense_type(&self) -> DefenseType {
        DefenseType::from(self.combat.defense_type())
    }
}

impl From<warcraft_core_unit::UnitCombat> for UnitCombat {
    fn from(combat: warcraft_core_unit::UnitCombat) -> Self {
        Self { combat }
    }
}

impl From<UnitCombat> for warcraft_core_unit::UnitCombat {
    fn from(unit_combat: UnitCombat) -> Self {
        unit_combat.combat
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::catalog::record::object::definition::unit::combat::CombatRecord;

    #[test]
    fn a_combat_reads_as_its_record_states() {
        let record = CombatRecord {
            hit_points: 300,
            regeneration_type: RegenerationType::Night,
            defense_type: DefenseType::HeavyArmor,
            ..CombatRecord::default()
        };
        let core_combat = warcraft_core_unit::UnitCombat::from(record);

        let combat = UnitCombat::from(core_combat);

        assert_eq!(combat.hit_points(), 300);
        assert_eq!(combat.regeneration_type(), RegenerationType::Night);
        assert_eq!(combat.defense_type(), DefenseType::HeavyArmor);
    }
}
