mod request;

use clap::Parser;
use domain_driven_design_application::layer::{Layer, PresentationLayer};
use request::Request;
use std::error;
use std::io::{self, Write};
use std::process::ExitCode;

pub(crate) type ProgramError = Box<dyn error::Error + Send + Sync>;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Parser)]
#[command(
    name = "warcraft-extractor",
    version,
    about = "Extracts the catalog, files and images of an installed Warcraft III"
)]
pub(crate) struct ExtractorArguments {
    #[command(subcommand)]
    request: Request,
}

impl Layer for ExtractorArguments {
    type Layer = PresentationLayer;
}

impl ExtractorArguments {
    pub(crate) fn try_respond_exit_code<Report: Write, Errors: Write>(
        &self,
        mut report: Report,
        mut errors: Errors,
    ) -> io::Result<ExitCode> {
        match self.request.try_compose_report() {
            Ok(program_report) => errors
                .write_all(program_report.remarks().as_bytes())
                .and_then(|()| report.write_all(program_report.text().as_bytes()))
                .map(|()| ExitCode::SUCCESS),
            Err(error) => {
                writeln!(errors, "warcraft-extractor: {error}").map(|()| ExitCode::FAILURE)
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::env;
    use std::fs;

    mod fixture {
        use super::*;

        pub(super) const STORAGE_DIRECTORY: &str = concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/../../infrastructure/archive/casc/tests/assets/fixtures/storage"
        );
        pub(super) const SOURCE_DIRECTORY: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/src");

        pub(super) struct ExtractorReport {
            pub(super) exit_code: ExitCode,
            pub(super) report: String,
            pub(super) errors: String,
        }

        pub(super) fn extractor_report_factory(arguments: &[&str]) -> ExtractorReport {
            let argument_sequence = ["warcraft-extractor"].iter().chain(arguments);
            let extractor_arguments = ExtractorArguments::parse_from(argument_sequence);
            let mut report = Vec::new();
            let mut errors = Vec::new();
            let exit_code = extractor_arguments
                .try_respond_exit_code(&mut report, &mut errors)
                .unwrap();
            ExtractorReport {
                exit_code,
                report: String::from_utf8(report).unwrap(),
                errors: String::from_utf8(errors).unwrap(),
            }
        }
    }

    #[test]
    fn the_paths_with_the_pattern_are_listed() {
        let arguments = ["paths", "--casc", fixture::STORAGE_DIRECTORY, "UNITS/"];

        let extractor_report = fixture::extractor_report_factory(&arguments);

        assert_eq!(extractor_report.exit_code, ExitCode::SUCCESS);
        assert_eq!(extractor_report.report, "units/unitdata.slk\n");
        assert_eq!(extractor_report.errors, "");
    }

    #[test]
    fn a_game_without_units_leaves_the_document_as_it_is() {
        let document_path = env::temp_dir().join("extraction_presentation_command_line.json");
        let path_text = document_path.to_str().unwrap();
        fs::write(&document_path, "a complete catalog").unwrap();
        let storage_directory = fixture::STORAGE_DIRECTORY;
        let arguments = ["catalog", "-c", storage_directory, "-o", path_text];

        let extractor_report = fixture::extractor_report_factory(&arguments);

        let document = fs::read_to_string(&document_path).unwrap();
        assert_eq!(extractor_report.exit_code, ExitCode::FAILURE);
        assert_eq!(extractor_report.report, "");
        assert!(
            extractor_report
                .errors
                .contains("the game contains no unit")
        );
        assert_eq!(document, "a complete catalog");
    }

    #[test]
    fn a_file_is_extracted_into_the_directory() {
        let directory_path = env::temp_dir().join("extraction_presentation_command_line_files");
        let path_text = directory_path.to_str().unwrap();
        let storage_directory = fixture::STORAGE_DIRECTORY;
        let arguments = [
            "files",
            "-c",
            storage_directory,
            "-o",
            path_text,
            "unitdata",
        ];

        let extractor_report = fixture::extractor_report_factory(&arguments);

        let content = fs::read_to_string(directory_path.join("units/unitdata.slk")).unwrap();
        assert_eq!(extractor_report.exit_code, ExitCode::SUCCESS);
        assert_eq!(extractor_report.report, "units/unitdata.slk\n");
        assert_eq!(content, "ID;PWXL;N;E");
    }

    #[test]
    fn a_damaged_image_is_an_error() {
        let storage_directory = fixture::STORAGE_DIRECTORY;
        let arguments = ["images", "-c", storage_directory, "-o", "/dev/null/a"];

        let extractor_report = fixture::extractor_report_factory(&arguments);

        assert_eq!(extractor_report.exit_code, ExitCode::FAILURE);
        assert!(
            extractor_report
                .errors
                .contains("the archive yields no textures/damaged.dds")
        );
    }

    #[test]
    fn a_directory_without_a_storage_is_an_error() {
        let source_directory = fixture::SOURCE_DIRECTORY;
        let argument_sequences = [
            ["catalog", "--casc", source_directory, "--output=a.json"],
            ["files", "--casc", source_directory, "--output=a"],
            ["paths", "--casc", source_directory, "a"],
        ];

        let extractor_reports = argument_sequences
            .map(|arguments| fixture::extractor_report_factory(&arguments));

        let results = extractor_reports
            .map(|extractor_report| (extractor_report.exit_code, extractor_report.errors));
        let errors = format!(
            "warcraft-extractor: no storage of Warcraft III was opened in {source_directory}: \
             File not found\nThe directory Data of an installed game was expected there.\n\
             To fix: set W3_CASC=<path to 'Warcraft III/Data'>\n     or pass --casc <PATH>\n\
             Typical locations:\n  Windows: C:\\Program Files (x86)\\Warcraft III\\Data\n  \
             Wine:    <WINEPREFIX>/drive_c/Program Files (x86)/Warcraft III/Data\n"
        );
        let [result, ..] = &results;
        assert_eq!(result, &(ExitCode::FAILURE, errors));
        assert_eq!(results, [(); 3].map(|()| result.clone()));
    }

    #[test]
    fn a_storage_that_is_no_directory_is_an_error() {
        let paths = ["/dev/null/absent", "/dev/null"];

        let errors = paths.map(|path| {
            let arguments = ["warcraft-extractor", "paths", "--casc", path];
            let error = ExtractorArguments::try_parse_from(arguments).unwrap_err();
            (error.exit_code(), error.to_string())
        });

        let [(exit_code, absence_text), (_, file_text)] = errors;
        assert_eq!(exit_code, 2);
        assert!(absence_text.contains("the storage of the game does not exist: /dev/null/absent"));
        assert!(absence_text.contains("To fix: set W3_CASC"));
        assert!(file_text.contains("the storage of the game is not a directory: /dev/null"));
    }
}
