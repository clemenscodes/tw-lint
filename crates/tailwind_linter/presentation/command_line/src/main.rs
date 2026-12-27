mod adapters;
mod arguments;
mod command_line;
mod environment;

use crate::arguments::Arguments;
use crate::command_line::CommandLine;
use crate::environment::Environment;
use clap::Parser;
use std::io::{IsTerminal, stderr, stdin, stdout};
use std::process::ExitCode;

fn main() -> ExitCode {
    let command_line = CommandLine::from((
        Arguments::parse(),
        Environment::from(stdout().is_terminal()),
    ));
    command_line.respond_exit_code(stdin().lock(), stdout().lock(), stderr())
}
