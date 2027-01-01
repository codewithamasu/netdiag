use crate::error::CliError;

#[derive(Debug)]
pub(super) enum CliCommand {
    Help,
    PlannedCommand(String),
    Resolve {
        host: String,
    },
    Check {
        host: String,
        port: u16,
        timeout_ms: u64,
    },
}

pub(super) fn parse(args: &[String]) -> Result<CliCommand, CliError> {
    let Some(command) = args.first() else {
        return Ok(CliCommand::Help);
    };

    match command.as_str() {
        "--help" | "-h" => {
            if let Some(argument) = args.get(1) {
                return Err(CliError::UnexpectedArgument(argument.clone()));
            }

            Ok(CliCommand::Help)
        }

        "resolve" => parse_resolve(args),
        "check" => parse_check(args),

        option if option.starts_with('-') => Err(CliError::UnknownOption(command.clone())),

        other => Err(CliError::UnknownCommand(other.to_owned())),
    }
}

fn parse_resolve(args: &[String]) -> Result<CliCommand, CliError> {
    let Some(host) = args.get(1) else {
        return Err(CliError::MissingArgument("<HOST>".to_owned()));
    };

    if host.starts_with('-') {
        return Err(CliError::UnknownOption(host.clone()));
    }

    if host.is_empty() {
        return Err(CliError::MissingArgument("<HOST>".to_owned()));
    }

    if let Some(extra) = args.get(2) {
        return Err(classify_extra_argument(extra));
    }

    Ok(CliCommand::Resolve { host: host.clone() })
}

fn parse_check(args: &[String]) -> Result<CliCommand, CliError> {
    let Some(host) = args.get(1) else {
        return Err(CliError::MissingArgument("<HOST>".to_owned()));
    };

    if host.starts_with('-') {
        return Err(CliError::UnknownOption(host.clone()));
    }

    if host.is_empty() {
        return Err(CliError::MissingArgument("<HOST>".to_owned()));
    }

    let Some(port) = args.get(2) else {
        return Err(CliError::MissingArgument("<PORT>".to_owned()));
    };

    if port.starts_with('-') {
        return Err(CliError::UnknownOption(port.clone()));
    }

    let port: u16 = port
        .parse()
        .map_err(|_| CliError::InvalidPort(port.clone()))?;

    let mut timeout_ms = 3000_u64;

    if let Some(option) = args.get(3) {
        if option != "--timeout-ms" {
            return Err(classify_extra_argument(option));
        }

        let Some(value) = args.get(4) else {
            return Err(CliError::MissingArgument("<MS>".to_owned()));
        };

        if value.starts_with('-') {
            return Err(CliError::UnknownOption(value.clone()));
        }

        timeout_ms = value
            .parse()
            .map_err(|_| CliError::InvalidTimeout(value.clone()))?;

        let range = 1..=60000;
        if !range.contains(&timeout_ms) {
            return Err(CliError::InvalidTimeout(value.clone()));
        }
        if let Some(extra) = args.get(5) {
            return Err(classify_extra_argument(extra));
        }
    }

    Ok(CliCommand::Check {
        host: host.clone(),
        port,
        timeout_ms,
    })
}

fn classify_extra_argument(argument: &str) -> CliError {
    if argument.starts_with('-') && argument != "--timeout-ms" {
        CliError::UnknownOption(argument.to_owned())
    } else {
        CliError::UnexpectedArgument(argument.to_owned())
    }
}
