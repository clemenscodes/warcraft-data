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
    name = "warcraft-keybind",
    version,
    about = "Generates the default template of CustomKeys.txt"
)]
pub(crate) struct KeybindArguments {
    #[command(subcommand)]
    request: Request,
}

impl Layer for KeybindArguments {
    type Layer = PresentationLayer;
}

impl KeybindArguments {
    pub(crate) fn try_respond_exit_code<Report: Write, Errors: Write>(
        &self,
        mut report: Report,
        mut errors: Errors,
    ) -> io::Result<ExitCode> {
        match self.request.try_compose_report() {
            Ok(text) => writeln!(report, "{text}").map(|()| ExitCode::SUCCESS),
            Err(error) => writeln!(errors, "warcraft-keybind: {error}").map(|()| ExitCode::FAILURE),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::env;
    use std::fs;

    #[test]
    fn the_template_of_the_game_replaces_the_file() {
        let template_path = env::temp_dir().join("keybind_presentation_command_line.txt");
        let path_text = template_path.to_str().unwrap();
        fs::write(&template_path, "a template of an earlier version").unwrap();
        let arguments = ["warcraft-keybind", "template", "--output", path_text];
        let keybind_arguments = KeybindArguments::parse_from(arguments);
        let mut report = Vec::new();
        let mut errors = Vec::new();

        let exit_code = keybind_arguments
            .try_respond_exit_code(&mut report, &mut errors)
            .unwrap();

        let text = fs::read_to_string(&template_path).unwrap();
        assert_eq!(exit_code, ExitCode::SUCCESS);
        assert_eq!(String::from_utf8(report).unwrap(), format!("{path_text}\n"));
        assert!(errors.is_empty());
        assert!(text.starts_with("[CmdAttack]\nHotkey=A\nButtonpos=3,0\n"));
    }

    #[test]
    fn a_path_without_a_file_ends_the_program_with_a_failure() {
        let arguments = ["warcraft-keybind", "template", "--output", "/"];
        let keybind_arguments = KeybindArguments::parse_from(arguments);
        let mut report = Vec::new();
        let mut errors = Vec::new();

        let exit_code = keybind_arguments
            .try_respond_exit_code(&mut report, &mut errors)
            .unwrap();

        let error_text = String::from_utf8(errors).unwrap();
        let expectation = "warcraft-keybind: the template cannot be created: the path / names no file\n";
        assert_eq!(exit_code, ExitCode::FAILURE);
        assert!(report.is_empty());
        assert_eq!(error_text, expectation);
    }
}
