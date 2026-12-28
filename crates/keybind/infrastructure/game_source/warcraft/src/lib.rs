mod translation;

use domain_driven_design_application::adapter::Adapter;
use domain_driven_design_application::anti_corruption_layer::AntiCorruptionLayer;
use domain_driven_design_application::layer::{InfrastructureLayer, Layer};
use domain_driven_design_application::port::{DrivenPort, Port};
use keybind_application::game::record::GameRecord;
use keybind_application::game::source;
use std::convert::Infallible;
use translation::GameTranslation;
use warcraft_application::catalog::Catalog;
use warcraft_application::catalog::record::CatalogRecord;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Default)]
pub struct GameSource {
    catalog: Catalog,
    catalog_record: CatalogRecord<'static>,
}

impl Layer for GameSource {
    type Layer = InfrastructureLayer;
}

impl Adapter for GameSource {}

impl AntiCorruptionLayer for GameSource {}

impl Port for GameSource {}

impl DrivenPort for GameSource {}

impl From<(Catalog, CatalogRecord<'static>)> for GameSource {
    fn from((catalog, catalog_record): (Catalog, CatalogRecord<'static>)) -> Self {
        Self {
            catalog,
            catalog_record,
        }
    }
}

impl source::GameSource for GameSource {
    type GameSourceError = Infallible;

    fn try_read_game(&self) -> Result<GameRecord, Self::GameSourceError> {
        let translation = GameTranslation::from((&self.catalog, self.catalog_record.clone()));
        Ok(GameRecord::from(translation))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use keybind_application::game::source::GameSource as _;

    #[test]
    fn a_catalog_and_its_record_read_as_a_game() {
        let game_source = GameSource::from((Catalog::default(), CatalogRecord::default()));

        let game_record = game_source.try_read_game();

        assert_eq!(game_record, Ok(GameRecord::default()));
    }
}
