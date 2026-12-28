use crate::error::CliError;
use crate::network::dns::DnsResolution;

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
pub(super) fn print_resolve(dns: &DnsResolution) {
    let formatted_ips = dns
        .addresses
        .iter()
        .map(|ip| format!("  - {}", ip))
        .collect::<Vec<String>>()
        .join("\n");
    let formatted_duration = match dns.duration {
        Some(d) => format!("{}ms", d.as_secs_f64() * 1000.0),
        None => String::from("IP Literal, dns lookup not required. "),
    };

    println!(
        r#"DNS Resolution
Target: {}

IP Addresses:
{}
Duration: {}"#,
        dns.target, formatted_ips, formatted_duration
    );
}
