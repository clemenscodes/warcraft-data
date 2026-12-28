use domain_driven_design_application::anti_corruption_layer::AntiCorruptionLayer;
use domain_driven_design_application::layer::{InfrastructureLayer, Layer};
use extraction_application::catalog_destination::record::object::definition::unit::mana_pool::ManaPool;
use warcraft_application::catalog::record::object::definition::unit::mana_pool::ManaPoolRecord;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Copy)]
pub(crate) struct ManaPoolTranslation {
    mana_pool: ManaPool,
}

impl Layer for ManaPoolTranslation {
    type Layer = InfrastructureLayer;
}

impl AntiCorruptionLayer for ManaPoolTranslation {}

impl From<ManaPool> for ManaPoolTranslation {
    fn from(mana_pool: ManaPool) -> Self {
        Self { mana_pool }
    }
}

impl From<ManaPoolTranslation> for ManaPoolRecord {
    fn from(translation: ManaPoolTranslation) -> Self {
        let ManaPool { mana, regeneration } = translation.mana_pool;
        Self { mana, regeneration }
    }
}
