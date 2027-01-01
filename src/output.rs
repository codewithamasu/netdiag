use crate::error::CliError;

use crate::network::dns::DnsResolution;
use crate::network::tcp::{ConnectionResult, ConnectionStatus};
use std::time::Duration;

pub(super) fn print_help() {
    println!(
        r#"NetDiag {} - Network Diagnostic CLI

USAGE:
    netdiag <COMMAND> [OPTIONS]

COMMANDS:
    resolve <HOST>             Resolve hostname to IP addresses
    check <HOST> <PORT>        Check TCP connectivity

OPTIONS:
    --timeout-ms <MS>          TCP connection timeout per address (default: 3000 ms, range: 1–60000 ms)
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

pub(super) fn print_tcp_check(
    host: &str,
    results: &[ConnectionResult],
    total_duration: Duration,
    port: u16,
) {
    let total_addresses = results.len();

    let connected_count = results
        .iter()
        .filter(|result| matches!(result.status, ConnectionStatus::Connected(_)))
        .count();

    let failed_count = results
        .iter()
        .filter(|result| matches!(result.status, ConnectionStatus::Failed(_)))
        .count();

    let skipped_count = results
        .iter()
        .filter(|result| matches!(result.status, ConnectionStatus::Skipped))
        .count();

    // Kumpulkan setiap baris output ke dalam Vec<String>
    let mut rows = Vec::with_capacity(total_addresses);

    for result in results {
        let address = result.address;

        let line = match &result.status {
            ConnectionStatus::Connected(duration) => {
                format!(
                    "{:<10} {}    Connected ({}ms)",
                    "[OK]",
                    address,
                    duration.as_millis()
                )
            }

            ConnectionStatus::Failed(error) => {
                format!("{:<10} {}    {}", "[FAIL]", address, error)
            }

            ConnectionStatus::Skipped => {
                format!(
                    "{:<10} {}    Timeout budget exhausted",
                    "[SKIPPED]", address
                )
            }
        };

        rows.push(line);
    }

    let formatted_rows = rows.join("\n");

    let status = if connected_count > 0 {
        "Reachable"
    } else if skipped_count == total_addresses {
        "Not Checked"
    } else {
        "Unreachable"
    };

    println!(
        r#"
NetDiag — TCP Connectivity Check

Target: {host}:{port}
Resolved: {total_addresses} addresses

{formatted_rows}

Summary:
  Total addresses : {total_addresses}
  Connected       : {connected_count}
  Failed          : {failed_count}
  Skipped         : {skipped_count}
  Duration        : {total_duration_ms}ms

Result: {status}
"#,
        total_duration_ms = total_duration.as_millis()
    );
}
