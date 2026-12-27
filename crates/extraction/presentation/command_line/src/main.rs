mod arguments;
mod catalog;
mod files;
mod installation;
mod paths;
mod report;

use arguments::ExtractorArguments;
use clap::Parser;
use std::io::{self, stderr, stdout};
use std::process::ExitCode;

fn main() -> io::Result<ExitCode> {
    let extractor_arguments = ExtractorArguments::parse();
    let report = stdout();
    let errors = stderr();
    extractor_arguments.try_respond_exit_code(report, errors)
}
