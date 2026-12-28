use std::process::ExitCode;

use crate::cli::{self, CliCommand};
use crate::network::dns::resolve;
use crate::output;

pub(super) fn run() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();

    match cli::parse(&args) {
        Ok(CliCommand::Help) => {
            output::print_help();
            ExitCode::SUCCESS
        }

        Ok(CliCommand::PlannedCommand(command)) => {
            output::print_not_implemented(&command);
            ExitCode::FAILURE
        }

        Ok(CliCommand::Resolve { host }) => match resolve(host.as_str()) {
            Ok(resolution) => {
                output::print_resolve(&resolution);
                ExitCode::SUCCESS
            }
            Err(error) => {
                eprintln!("{}", error);
                ExitCode::FAILURE
            }
        },

        Err(error) => {
            output::print_error(&error);
            ExitCode::from(2)
        }
    }
}
