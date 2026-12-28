pub mod aggregation;
pub mod catalog_extraction;
pub mod composition;
pub mod source_file;

mod error;

use crate::archive::Archive;
use crate::archive::paths::path::ArchivePath;
use crate::catalog_destination::CatalogDestination;
use crate::catalog_destination::record::CatalogRecord;
use aggregation::AggregationError;
use catalog_extraction::CatalogExtraction;
use composition::AggregatorComposition;
use domain_driven_design_application::application_service::ApplicationService;
use domain_driven_design_application::command::SynchronousCommandHandler;
use domain_driven_design_application::layer::{ApplicationLayer, Layer};
use extraction_core_aggregation::Aggregation;
use extraction_core_rule::Rule;
use extraction_core_rule::archive_path;
use extraction_core_rule::game_data::GameData;
use extraction_core_rule::source_file::SourceFile;
use source_file::SourceFileError;

pub use error::AggregatorError;

type CompositionArchiveError<Composition> = <<Composition as AggregatorComposition>::Archive as Archive>::ArchiveError;

type CompositionCatalogDestinationError<Composition> = <<Composition as AggregatorComposition>::CatalogDestination as CatalogDestination>::CatalogDestinationError;

type CompositionAggregatorError<Composition> = AggregatorError<
    CompositionArchiveError<Composition>,
    CompositionCatalogDestinationError<Composition>,
>;

pub struct Aggregator<Composition: AggregatorComposition> {
    archive: Composition::Archive,
    catalog_destination: Composition::CatalogDestination,
}

impl<Composition: AggregatorComposition> Layer for Aggregator<Composition> {
    type Layer = ApplicationLayer;
}

impl<Composition: AggregatorComposition> ApplicationService for Aggregator<Composition> {}

impl<Composition: AggregatorComposition>
    From<(Composition::Archive, Composition::CatalogDestination)> for Aggregator<Composition>
{
    fn from(
        (archive, catalog_destination): (Composition::Archive, Composition::CatalogDestination),
    ) -> Self {
        Self {
            archive,
            catalog_destination,
        }
    }
}

impl<Composition: AggregatorComposition> Aggregator<Composition> {
    fn try_append_file(
        &self,
        game_data: GameData,
        path: &ArchivePath,
    ) -> Result<GameData, CompositionAggregatorError<Composition>> {
        let source_path = archive_path::ArchivePath::from(path.text());
        if !GameData::recognizes_path(&source_path) {
            return Ok(game_data);
        }
        let content = self.archive.try_read_file(path).map_err(|error| {
            AggregatorError::ArchiveFile {
                archive_path: path.clone(),
                error,
            }
        })?;
        SourceFile::try_from((source_path, content.bytes()))
            .map(|source_file| game_data.append_file(&source_file))
            .map_err(|error| {
                let error = SourceFileError::from(error);
                AggregatorError::SourceFile { error }
            })
    }
}

impl<Composition: AggregatorComposition> SynchronousCommandHandler<CatalogExtraction>
    for Aggregator<Composition>
{
    type Outcome = Result<(), CompositionAggregatorError<Composition>>;

    fn dispatch_command(&self, _: CatalogExtraction) -> Self::Outcome {
        let archive_paths = self
            .archive
            .try_list_paths()
            .map_err(|error| AggregatorError::ArchiveIndex { error })?;
        let game_data = archive_paths
            .into_iter()
            .try_fold(GameData::default(), |game_data, path| {
                self.try_append_file(game_data, &path)
            })?;
        let record = extraction_core_record::CatalogRecord::try_from(Aggregation::from(game_data))
            .map(CatalogRecord::from)
            .map_err(|error| {
                let error = AggregationError::from(error);
                AggregatorError::Aggregation { error }
            })?;
        self.catalog_destination
            .try_write_catalog(&record)
            .map_err(|error| AggregatorError::CatalogDestination { error })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::archive::tests::fixture::Archive as ArchiveAdapter;
    use crate::catalog_destination::tests::fixture::CatalogDestination as CatalogDestinationAdapter;

    mod fixture {
        use super::*;

        pub(super) const COMMAND_PATH: &str = "war3.w3mod:units/commandfunc.txt";

        pub(super) const FILES: [(&str, &str); 8] = [
            (
                "war3.w3mod:units/unitbalance.slk",
                r#"ID;P
C;X1;Y1;K"unitBalanceID"
C;X1;Y2;K"hfoo"
E
"#,
            ),
            (
                "war3.w3mod:units/itemdata.slk",
                r#"ID;P
C;X1;Y1;K"itemID"
C;X2;Y1;K"class"
C;X1;Y2;K"phea"
C;X2;Y2;K"Permanent"
E
"#,
            ),
            (
                "war3.w3mod:_locales/enus.w3mod:units/humanunitstrings.txt",
                "[hfoo]\nName=Footman\n",
            ),
            (
                "war3.w3mod:_locales/enus.w3mod:units/itemstrings.txt",
                "[phea]\nName=Potion\n",
            ),
            ("war3.w3mod:units/miscgame.txt", "[Misc]\nMaxHeroLevel=10\n"),
            (COMMAND_PATH, "[CmdMove]\nTip=Move\n"),
            (
                "war3.w3mod:units/unitabilities.slk",
                r#"ID;P
C;X1;Y1;K"unitAbilID"
C;X2;Y1;K"abilList"
C;X1;Y2;K"hfoo"
C;X2;Y2;K"Adef"
E
"#,
            ),
            (
                "war3.w3mod:_locales/enus.w3mod:units/humanabilitystrings.txt",
                "[Adef]\nName=Defend\n",
            ),
        ];

        pub(super) struct Composition;

        impl AggregatorComposition for Composition {
            type Archive = ArchiveAdapter;
            type CatalogDestination = CatalogDestinationAdapter;
        }

        pub(super) fn game_aggregator_factory() -> Aggregator<Composition> {
            let files = FILES.map(|(path_text, text)| (path_text, Some(Vec::from(text))));
            Aggregator::from((
                ArchiveAdapter::from(files),
                CatalogDestinationAdapter::default(),
            ))
        }

        pub(super) fn aggregator_factory(
            files: [(&str, Option<Vec<u8>>); 2],
        ) -> Aggregator<Composition> {
            let archive = ArchiveAdapter::from(files);
            Aggregator::from((archive, CatalogDestinationAdapter::default()))
        }
    }

    #[test]
    fn the_catalog_contains_the_objects_of_the_files_a_rule_recognizes() {
        let aggregator = fixture::game_aggregator_factory();

        aggregator.dispatch_command(CatalogExtraction).unwrap();

        let records = aggregator.catalog_destination.records();
        let identities: Vec<&str> = records
            .iter()
            .flat_map(|record| &record.objects)
            .map(|object| object.identity.as_str())
            .collect();
        let expectation = ["Adef", "AHbu", "CmdMove", "hfoo", "phea"];
        assert_eq!(identities, expectation);
    }

    #[test]
    fn an_archive_that_lists_no_paths_is_an_error() {
        let archive = ArchiveAdapter::from([]);
        let catalog_destination = CatalogDestinationAdapter::default();
        let aggregator: Aggregator<fixture::Composition> = Aggregator::from((
            archive,
            catalog_destination,
        ));

        let error = aggregator.dispatch_command(CatalogExtraction).unwrap_err();

        let expectation = AggregatorError::ArchiveIndex {
            error: String::from("the archive is empty"),
        };
        assert_eq!(error, expectation);
    }

    #[test]
    fn an_absent_file_is_an_error() {
        let aggregator = fixture::aggregator_factory([
            (fixture::COMMAND_PATH, None),
            ("a.txt", None),
        ]);

        let error = aggregator.dispatch_command(CatalogExtraction).unwrap_err();

        let expectation = AggregatorError::ArchiveFile {
            archive_path: ArchivePath::from(String::from(fixture::COMMAND_PATH)),
            error: String::from("the file is absent"),
        };
        assert_eq!(error, expectation);
    }

    #[test]
    fn a_file_that_is_no_text_is_an_error() {
        let content = Vec::from([0xFF]);
        let aggregator = fixture::aggregator_factory([
            (fixture::COMMAND_PATH, Some(content)),
            ("a.txt", None),
        ]);

        let error = aggregator.dispatch_command(CatalogExtraction).unwrap_err();

        let source_path = archive_path::ArchivePath::from(fixture::COMMAND_PATH);
        let source_error = SourceFile::try_from((source_path, &[0xFF][..]))
            .map_err(SourceFileError::from)
            .unwrap_err();
        let expectation = AggregatorError::SourceFile {
            error: source_error,
        };
        assert_eq!(error, expectation);
    }

    #[test]
    fn a_catalog_the_destination_cannot_create_is_an_error() {
        let mut aggregator = fixture::game_aggregator_factory();
        aggregator.catalog_destination.error = Some(String::from("the disk is full"));

        let error = aggregator.dispatch_command(CatalogExtraction).unwrap_err();

        let expectation = AggregatorError::CatalogDestination {
            error: String::from("the disk is full"),
        };
        assert_eq!(error, expectation);
    }

    #[test]
    fn an_incomplete_catalog_never_reaches_the_destination() {
        let content = Vec::from("[CmdMove]\nTip=Move\n");
        let aggregator = fixture::aggregator_factory([
            (fixture::COMMAND_PATH, Some(content)),
            ("war3.w3mod:sound/a.flac", None),
        ]);

        let error = aggregator.dispatch_command(CatalogExtraction).unwrap_err();

        let expectation = AggregatorError::Aggregation {
            error: AggregationError::UnitAbsence,
        };
        assert_eq!(error, expectation);
        assert_eq!(aggregator.catalog_destination.records(), []);
    }
}
