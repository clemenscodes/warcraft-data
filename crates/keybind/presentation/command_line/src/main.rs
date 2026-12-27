mod arguments;
mod template;

use arguments::KeybindArguments;
use clap::Parser;
use std::io::{self, stderr, stdout};
use std::process::ExitCode;

fn main() -> io::Result<ExitCode> {
    let keybind_arguments = KeybindArguments::parse();
    let report = stdout();
    let errors = stderr();
    keybind_arguments.try_respond_exit_code(report, errors)
}
