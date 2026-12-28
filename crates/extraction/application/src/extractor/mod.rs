pub mod composition;
pub mod file_extraction;
pub mod report;
pub mod selection_extraction;

use crate::archive::Archive;
use crate::content::FileContent;
use crate::error::ExtractionError;
use crate::file_destination::FileDestination;
use crate::file_destination::path::DestinationPath;
use crate::image::Image;
use crate::image::blizzard_picture::BlizzardPictureError;
use crate::image::decoder::ImageDecoder;
use crate::image::encoder::ImageEncoder;
use crate::image::format::ImageFormat;
use crate::selection::Selection;
use crate::selection::targets::target::{Representation, Target};
use composition::ExtractorComposition;
use domain_driven_design_application::application_service::ApplicationService;
use domain_driven_design_application::command::SynchronousCommandHandler;
use domain_driven_design_application::layer::{ApplicationLayer, Layer};
use extraction_core_image::blizzard_picture::BlizzardPicture;
use file_extraction::FileExtraction;
use report::ExtractionReport;
use report::undecoded_image::{DecodeError, UndecodedImage};
use selection_extraction::SelectionExtraction;

type CompositionArchiveError<Composition> = <<Composition as ExtractorComposition>::Archive as Archive>::ArchiveError;

type CompositionImageDecoderError<Composition> = <<Composition as ExtractorComposition>::ImageDecoder as ImageDecoder>::ImageDecoderError;

type CompositionImageEncoderError<Composition> = <<Composition as ExtractorComposition>::ImageEncoder as ImageEncoder>::ImageEncoderError;

type CompositionFileDestinationError<Composition> = <<Composition as ExtractorComposition>::FileDestination as FileDestination>::FileDestinationError;

type CompositionExtractionError<Composition> = ExtractionError<
    CompositionArchiveError<Composition>,
    CompositionImageEncoderError<Composition>,
    CompositionFileDestinationError<Composition>,
>;

type CompositionReport<Composition> = ExtractionReport<CompositionImageDecoderError<Composition>>;

type ExtractionOutcome<Composition> = Result<
    CompositionReport<Composition>,
    CompositionExtractionError<Composition>,
>;

pub struct Extractor<Composition: ExtractorComposition> {
    archive: Composition::Archive,
    image_decoder: Composition::ImageDecoder,
    image_encoder: Composition::ImageEncoder,
    file_destination: Composition::FileDestination,
}

impl<Composition: ExtractorComposition> Layer for Extractor<Composition> {
    type Layer = ApplicationLayer;
}

impl<Composition: ExtractorComposition> ApplicationService for Extractor<Composition> {}

impl<Composition: ExtractorComposition>
    From<(
        Composition::Archive,
        Composition::ImageDecoder,
        Composition::ImageEncoder,
        Composition::FileDestination,
    )> for Extractor<Composition>
{
    fn from(
        (archive, image_decoder, image_encoder, file_destination): (
            Composition::Archive,
            Composition::ImageDecoder,
            Composition::ImageEncoder,
            Composition::FileDestination,
        ),
    ) -> Self {
        Self {
            archive,
            image_decoder,
            image_encoder,
            file_destination,
        }
    }
}

impl<Composition: ExtractorComposition> Extractor<Composition> {
    fn try_extract_file(
        &self,
        report: CompositionReport<Composition>,
        extraction: FileExtraction,
    ) -> ExtractionOutcome<Composition> {
        let archive_path = extraction.archive_path();
        let content = self.archive.try_read_file(archive_path).map_err(|error| {
            ExtractionError::ArchiveFile {
                archive_path: archive_path.clone(),
                error,
            }
        })?;
        extraction
            .targets()
            .into_iter()
            .try_fold(report, |report, target| match target.representation() {
                Representation::Content => {
                    let destination_path = target.destination_path().clone();
                    self.try_write_file(report, destination_path, &content)
                }
                Representation::Image => {
                    self.try_extract_image(report, &extraction, target, &content)
                }
            })
    }

    fn try_extract_image(
        &self,
        report: CompositionReport<Composition>,
        extraction: &FileExtraction,
        target: &Target,
        content: &FileContent,
    ) -> ExtractionOutcome<Composition> {
        let archive_path = extraction.archive_path();
        let image_format = ImageFormat::from(archive_path);
        match self.try_decode_image(image_format, content) {
            Ok(image) => {
                let image_content = self.image_encoder.try_encode_image(&image).map_err(
                    |error| ExtractionError::ImageEncoder {
                        archive_path: archive_path.clone(),
                        error,
                    },
                )?;
                let file_extension = self.image_encoder.file_extension();
                let destination_path = target.destination_path().replace_extension(file_extension);
                self.try_write_file(report, destination_path, &image_content)
            }
            Err(error) => {
                let undecoded_image = UndecodedImage::from((archive_path.clone(), error));
                Ok(report.append_image(undecoded_image))
            }
        }
    }

    fn try_decode_image(
        &self,
        image_format: ImageFormat,
        content: &FileContent,
    ) -> Result<Image, DecodeError<CompositionImageDecoderError<Composition>>> {
        match image_format {
            ImageFormat::BlizzardPicture => BlizzardPicture::try_from(content.bytes())
                .map(extraction_core_image::Image::from)
                .map(Image::from)
                .map_err(|error| {
                    let error = BlizzardPictureError::from(error);
                    DecodeError::BlizzardPicture { error }
                }),
            ImageFormat::ForeignFormat => self
                .image_decoder
                .try_decode_image(content)
                .map_err(|error| DecodeError::ImageDecoder { error }),
        }
    }

    fn try_write_file(
        &self,
        report: CompositionReport<Composition>,
        destination_path: DestinationPath,
        content: &FileContent,
    ) -> ExtractionOutcome<Composition> {
        match self
            .file_destination
            .try_write_file(&destination_path, content)
        {
            Ok(()) => Ok(report.append_path(destination_path)),
            Err(error) => Err(ExtractionError::FileDestination {
                destination_path,
                error,
            }),
        }
    }
}

impl<Composition: ExtractorComposition> SynchronousCommandHandler<FileExtraction>
    for Extractor<Composition>
{
    type Outcome = ExtractionOutcome<Composition>;

    fn dispatch_command(&self, extraction: FileExtraction) -> Self::Outcome {
        let report = ExtractionReport::default();
        self.try_extract_file(report, extraction)
    }
}

impl<Composition, SelectionType> SynchronousCommandHandler<SelectionExtraction<SelectionType>>
    for Extractor<Composition>
where
    Composition: ExtractorComposition,
    SelectionType: Selection,
{
    type Outcome = ExtractionOutcome<Composition>;

    fn dispatch_command(&self, extraction: SelectionExtraction<SelectionType>) -> Self::Outcome {
        let selection = extraction.selection();
        self.archive
            .try_list_paths()
            .map_err(|error| ExtractionError::ArchiveIndex { error })?
            .into_iter()
            .map(|archive_path| {
                let targets = selection.select_targets(&archive_path);
                (archive_path, targets)
            })
            .filter(|(_, targets)| targets.target_count() > 0)
            .map(FileExtraction::from)
            .try_fold(ExtractionReport::default(), |report, file_extraction| {
                self.try_extract_file(report, file_extraction)
            })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::archive::paths::path::ArchivePath;
    use crate::archive::tests::fixture::Archive as ArchiveAdapter;
    use crate::file_destination::tests::fixture::FileDestination as FileDestinationAdapter;
    use crate::image::decoder::tests::fixture::ImageDecoder as ImageDecoderAdapter;
    use crate::image::encoder::tests::fixture::ImageEncoder as ImageEncoderAdapter;
    use crate::image::tests::fixture::image_factory;
    use crate::selection::pattern::PathPattern;
    use crate::selection::targets::Targets;
    use extraction_core_image::blizzard_picture::tests::fixture::picture_bytes_factory;

    mod fixture {
        use super::*;

        pub(super) struct Composition;

        impl ExtractorComposition for Composition {
            type Archive = ArchiveAdapter;
            type ImageDecoder = ImageDecoderAdapter;
            type ImageEncoder = ImageEncoderAdapter;
            type FileDestination = FileDestinationAdapter;
        }

        pub(super) struct Selection;

        impl Layer for Selection {
            type Layer = ApplicationLayer;
        }

        impl crate::selection::Selection for Selection {
            fn select_targets(&self, archive_path: &ArchivePath) -> Targets {
                let destination_path = DestinationPath::from(archive_path);
                [Representation::Content, Representation::Image]
                    .into_iter()
                    .map(|representation| Target::from((destination_path.clone(), representation)))
                    .collect()
            }
        }

        pub(super) fn extractor_factory(archive: ArchiveAdapter) -> Extractor<Composition> {
            let image_encoder = ImageEncoderAdapter::default();
            let file_destination = FileDestinationAdapter::default();
            Extractor::from((
                archive,
                ImageDecoderAdapter,
                image_encoder,
                file_destination,
            ))
        }

        pub(super) fn image_extraction_factory(text: &str) -> FileExtraction {
            let archive_path = ArchivePath::from(String::from(text));
            let destination_path = DestinationPath::from(&archive_path);
            let target = Target::from((destination_path, Representation::Image));
            FileExtraction::from((archive_path, Targets::from_iter([target])))
        }
    }

    #[test]
    fn a_pattern_extracts_the_content_of_every_path_that_contains_it() {
        let archive = ArchiveAdapter::from([
            ("scripts/common.ai", Some(vec![1])),
            ("scripts/common.j", Some(vec![2])),
            ("units/unitdata.slk", None),
        ]);
        let extractor = fixture::extractor_factory(archive);
        let extraction = SelectionExtraction::from(PathPattern::from("common."));

        let report = extractor.dispatch_command(extraction).unwrap();

        let files = extractor.file_destination.files();
        let expectation = [
            (String::from("scripts/common.ai"), vec![1]),
            (String::from("scripts/common.j"), vec![2]),
        ];
        assert_eq!(files, expectation);
        assert_eq!(report.destination_paths().len(), 2);
        assert_eq!(report.undecoded_images(), []);
    }

    #[test]
    fn a_selection_extracts_a_file_to_each_of_its_targets() {
        let archive = ArchiveAdapter::from([("icons/a.dds", Some(vec![1]))]);
        let extractor = fixture::extractor_factory(archive);
        let extraction = SelectionExtraction::from(fixture::Selection);

        extractor.dispatch_command(extraction).unwrap();

        let files = extractor.file_destination.files();
        let pixel_bytes = image_factory().pixel_bytes().to_vec();
        let expectation = [
            (String::from("icons/a.dds"), vec![1]),
            (String::from("icons/a.png"), pixel_bytes),
        ];
        assert_eq!(files, expectation);
    }

    #[test]
    fn an_image_of_the_format_of_blizzard_needs_no_decoder() {
        let archive = ArchiveAdapter::from([("icons/a.blp", Some(picture_bytes_factory()))]);
        let extractor = fixture::extractor_factory(archive);
        let extraction = fixture::image_extraction_factory("icons/a.blp");

        extractor.dispatch_command(extraction).unwrap();

        let files = extractor.file_destination.files();
        let pixel_bytes = image_factory().pixel_bytes().to_vec();
        assert_eq!(files, [(String::from("icons/a.png"), pixel_bytes)]);
    }

    #[test]
    fn an_undecoded_image_is_reported_and_the_extraction_continues() {
        let archive = ArchiveAdapter::from([
            ("a.blp", Some(vec![1])),
            ("b.dds", Some(vec![])),
            ("c.dds", Some(vec![1])),
        ]);
        let extractor = fixture::extractor_factory(archive);
        let extraction = SelectionExtraction::from(fixture::Selection);

        let report = extractor.dispatch_command(extraction).unwrap();

        let errors: Vec<&DecodeError<String>> = report
            .undecoded_images()
            .iter()
            .map(UndecodedImage::error)
            .collect();
        let expectation = [
            &DecodeError::BlizzardPicture {
                error: BlizzardPictureError::Signature,
            },
            &DecodeError::ImageDecoder {
                error: String::from("the image is empty"),
            },
        ];
        assert_eq!(errors, expectation);
        assert_eq!(report.destination_paths().len(), 4);
    }

    #[test]
    fn an_archive_that_lists_no_paths_is_an_error() {
        let archive = ArchiveAdapter::from([]);
        let extractor = fixture::extractor_factory(archive);
        let extraction = SelectionExtraction::from(PathPattern::default());

        let error = extractor.dispatch_command(extraction).unwrap_err();

        let expectation = ExtractionError::ArchiveIndex {
            error: String::from("the archive is empty"),
        };
        assert_eq!(error, expectation);
    }

    #[test]
    fn an_absent_file_is_an_error() {
        let archive = ArchiveAdapter::from([("a.dds", None)]);
        let extractor = fixture::extractor_factory(archive);
        let extraction = fixture::image_extraction_factory("a.dds");

        let error = extractor.dispatch_command(extraction).unwrap_err();

        let expectation = ExtractionError::ArchiveFile {
            archive_path: ArchivePath::from(String::from("a.dds")),
            error: String::from("the file is absent"),
        };
        assert_eq!(error, expectation);
    }

    #[test]
    fn an_image_the_encoder_cannot_encode_is_an_error() {
        let archive = ArchiveAdapter::from([("a.dds", Some(vec![1]))]);
        let mut extractor = fixture::extractor_factory(archive);
        extractor.image_encoder.error = Some(String::from("the image is too large"));
        let extraction = fixture::image_extraction_factory("a.dds");

        let error = extractor.dispatch_command(extraction).unwrap_err();

        let expectation = ExtractionError::ImageEncoder {
            archive_path: ArchivePath::from(String::from("a.dds")),
            error: String::from("the image is too large"),
        };
        assert_eq!(error, expectation);
    }

    #[test]
    fn a_file_the_destination_cannot_create_is_an_error() {
        let archive = ArchiveAdapter::from([("a.dds", Some(vec![1]))]);
        let mut extractor = fixture::extractor_factory(archive);
        extractor.file_destination.error = Some(String::from("the disk is full"));
        let extraction = fixture::image_extraction_factory("a.dds");

        let error = extractor.dispatch_command(extraction).unwrap_err();

        let archive_path = ArchivePath::from(String::from("a.png"));
        let expectation = ExtractionError::FileDestination {
            destination_path: DestinationPath::from(&archive_path),
            error: String::from("the disk is full"),
        };
        assert_eq!(error, expectation);
    }
}
