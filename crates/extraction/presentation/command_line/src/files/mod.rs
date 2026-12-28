use crate::arguments::ProgramError;
use crate::installation::Installation;
use crate::report::ProgramReport;
use clap::Args;
use domain_driven_design_application::command::SynchronousCommandHandler;
use domain_driven_design_application::layer::{Layer, PresentationLayer};
use extraction_application::extractor::Extractor;
use extraction_application::extractor::composition::ExtractorComposition;
use extraction_application::extractor::selection_extraction::SelectionExtraction;
use extraction_application::selection::Selection;
use extraction_application::selection::image_pattern::ImagePattern;
use extraction_application::selection::pattern::PathPattern;
use extraction_infrastructure_archive_casc::Archive;
use extraction_infrastructure_file_destination_directory::FileDestination;
use extraction_infrastructure_image_decoder_direct_draw_surface::ImageDecoder;
use extraction_infrastructure_image_encoder_portable_network_graphics::ImageEncoder;
use std::path::PathBuf;

struct FileComposition;

impl ExtractorComposition for FileComposition {
    type Archive = Archive;
    type ImageDecoder = ImageDecoder;
    type ImageEncoder = ImageEncoder;
    type FileDestination = FileDestination;
}

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Args)]
pub(crate) struct FileArguments {
    #[command(flatten)]
    installation: Installation,
    #[arg(
        short = 'o',
        long = "output",
        value_name = "DIRECTORY",
        help = "The directory that receives the files"
    )]
    directory_path: PathBuf,
    #[arg(
        value_name = "PATTERN",
        help = "A part of the paths to extract, in any case",
        default_value = ""
    )]
    pattern: String,
}

impl Layer for FileArguments {
    type Layer = PresentationLayer;
}

impl FileArguments {
    pub(crate) fn try_extract_files(&self) -> Result<ProgramReport, ProgramError> {
        let path_pattern = PathPattern::from(self.pattern.as_str());
        self.try_extract_selection(path_pattern)
    }

    pub(crate) fn try_extract_images(&self) -> Result<ProgramReport, ProgramError> {
        let path_pattern = PathPattern::from(self.pattern.as_str());
        let image_pattern = ImagePattern::from(path_pattern);
        self.try_extract_selection(image_pattern)
    }

    fn try_extract_selection<SelectionType: Selection>(
        &self,
        selection: SelectionType,
    ) -> Result<ProgramReport, ProgramError> {
        let archive = self.installation.try_open_archive()?;
        let file_destination = FileDestination::from(self.directory_path.clone());
        let extractor: Extractor<FileComposition> = Extractor::from((
            archive,
            ImageDecoder,
            ImageEncoder,
            file_destination,
        ));
        let extraction_report = extractor.dispatch_command(SelectionExtraction::from(selection))?;
        let report = ProgramReport::from_iter(extraction_report.destination_paths());
        Ok(report.append_remarks(extraction_report.undecoded_images()))
    }
}
