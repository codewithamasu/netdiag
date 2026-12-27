use crate::error::CliError;

pub(super) fn print_help() {
    println!(
        r#"NetDiag {} - Network Diagnostic CLI

USAGE:
    netdiag <COMMAND> [OPTIONS]

COMMANDS:
    resolve <HOST>             Resolve hostname to IP addresses
    check <HOST> <PORT>        Check TCP connectivity

OPTIONS:
    --timeout-ms <MS>          TCP connection timeout (default: 3000)
    -h, --help                 Print help information
"#,
        env!("CARGO_PKG_VERSION")
    );
}

pub(super) fn print_error(error: &CliError) {
    eprintln!("{error}");
    eprintln!("Run 'netdiag --help' for usage information.");
}

pub(super) fn print_not_implemented(command: &str) {
    eprintln!("error: command '{command}' is not implemented yet");
    eprintln!("This command will be available in a later development phase.");
    eprintln!("Run 'netdiag --help' for usage information.");
}
pub(super) fn print_resolve_not_implemented(host: &str) {
    eprintln!("error: DNS Resolution for '{host}' is not implemented yet");
    eprintln!("This command will be available in a later development phase.");
    eprintln!("Run 'netdiag --help' for usage information.");
}
