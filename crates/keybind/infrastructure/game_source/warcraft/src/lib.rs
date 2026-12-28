mod translation;

use domain_driven_design_application::adapter::Adapter;
use domain_driven_design_application::anti_corruption_layer::AntiCorruptionLayer;
use domain_driven_design_application::layer::{InfrastructureLayer, Layer};
use domain_driven_design_application::port::{DrivenPort, Port};
use keybind_application::game::record::GameRecord;
use keybind_application::game::source;
use translation::GameTranslation;
use warcraft_application::catalog::source::CatalogSource;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Copy, Default)]
pub struct GameSource<Source> {
    catalog_source: Source,
}

impl<Source> Layer for GameSource<Source> {
    type Layer = InfrastructureLayer;
}

impl<Source> Adapter for GameSource<Source> {}

impl<Source> AntiCorruptionLayer for GameSource<Source> {}

impl<Source> Port for GameSource<Source> {}

impl<Source> DrivenPort for GameSource<Source> {}

impl<Source: CatalogSource> From<Source> for GameSource<Source> {
    fn from(catalog_source: Source) -> Self {
        Self { catalog_source }
    }
}

impl<Source: CatalogSource> source::GameSource for GameSource<Source> {
    type GameSourceError = Source::CatalogSourceError;

    fn try_read_game(&self) -> Result<GameRecord, Self::GameSourceError> {
        let catalog_record = self.catalog_source.try_read_catalog()?;
        let translation = GameTranslation::from(catalog_record);
        Ok(GameRecord::from(translation))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use keybind_application::game::source::GameSource as _;
    use warcraft_application::catalog::record::CatalogRecord;

    mod fixture {
        use super::*;

        pub(super) struct CatalogSource {
            pub(super) catalog_record: Result<CatalogRecord<'static>, String>,
        }

        impl Layer for CatalogSource {
            type Layer = InfrastructureLayer;
        }

        impl Adapter for CatalogSource {}

        impl Port for CatalogSource {}

        impl DrivenPort for CatalogSource {}

        impl warcraft_application::catalog::source::CatalogSource for CatalogSource {
            type CatalogSourceError = String;

            fn try_read_catalog(&self) -> Result<CatalogRecord<'static>, Self::CatalogSourceError> {
                self.catalog_record.clone()
            }
        }
    }

    #[test]
    fn a_catalog_reads_as_a_game_and_an_error_remains_the_error_of_its_source() {
        let error = String::from("the catalog has no document");
        let catalog_records = [Ok(CatalogRecord::default()), Err(error.clone())];

        let game_records = catalog_records.map(|catalog_record| {
            let catalog_source = fixture::CatalogSource { catalog_record };
            GameSource::from(catalog_source).try_read_game()
        });

        assert_eq!(game_records, [Ok(GameRecord::default()), Err(error)]);
    }
}
