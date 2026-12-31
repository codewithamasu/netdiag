use std::fmt;

#[derive(Debug)]
pub(super) enum CliError {
    UnknownOption(String),
    UnknownCommand(String),
    UnexpectedArgument(String),
    MissingArgument(String),
    InvalidPort(String),
    InvalidTimeout(String),
}

impl fmt::Display for CliError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::UnknownOption(option) => {
                write!(f, "error: unknown option '{}'", option)
            }
            Self::UnknownCommand(command) => {
                write!(f, "error: unknown command '{}'", command)
            }
            Self::UnexpectedArgument(argument) => {
                write!(f, "error: unexpected argument '{}'", argument)
            }
            Self::MissingArgument(argument) => {
                write!(f, "error: missing required argument '{}'", argument)
            }
            Self::InvalidPort(command) => {
                write!(f, "error: invalid port '{}'", command)
            }
            Self::InvalidTimeout(argument) => {
                write!(f, "error: invalid timeout '{}'", argument)
            }
        }
    }
}

impl std::error::Error for CliError {}
