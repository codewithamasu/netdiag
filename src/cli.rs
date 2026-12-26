use crate::error::CliError;

#[derive(Debug)]
pub(super) enum CliCommand {
    Help,
    PlannedCommand(String),
}

pub(super) fn parse(args: &[String]) -> Result<CliCommand, CliError> {
    // if .first() is Some(), then save it to command,
    // else, return OK()
    let Some(command) = args.first() else {
        return Ok(CliCommand::Help);
    };

    // change from &String to &str / slice
    // println!("{}", command.as_str());

    match command.as_str() {
        "--help" | "-h" => {
            // if there is extra args (true/Some) after --help or -h then it'll run the block and return Err!
            // else (false/None), skip the block code
            if let Some(argument) = args.get(1) {
                return Err(CliError::UnexpectedArgument(argument.clone()));
            }

            Ok(CliCommand::Help)
        }

        "resolve" | "check" => Ok(CliCommand::PlannedCommand(command.clone())),

        option if option.starts_with('-') => Err(CliError::UnknownOption(command.clone())),

        other => Err(CliError::UnknownCommand(other.to_owned())),
    }
}
