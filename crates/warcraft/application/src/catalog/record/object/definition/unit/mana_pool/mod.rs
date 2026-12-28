use domain_driven_design_application::layer::{ApplicationLayer, Layer};
use warcraft_core_quantity::RegenerationRate;
use warcraft_core_unit::ManaPool;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Copy, Default)]
pub struct ManaPoolRecord {
    pub mana: u32,
    pub regeneration: u32,
}

impl Layer for ManaPoolRecord {
    type Layer = ApplicationLayer;
}

impl From<ManaPoolRecord> for ManaPool {
    fn from(record: ManaPoolRecord) -> Self {
        let ManaPoolRecord { mana, regeneration } = record;
        let regeneration_rate = RegenerationRate::from(regeneration);
        Self::from((mana, regeneration_rate))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_record_of_a_mana_pool_converts_into_its_counterpart_of_the_core() {
        let record = ManaPoolRecord {
            mana: 200,
            regeneration: 500,
        };

        let counterpart = ManaPool::from(record);

        let expectation = ManaPool::from((200, RegenerationRate::from(500)));
        assert_eq!(counterpart, expectation);
    }
}
