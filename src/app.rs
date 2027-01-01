use std::process::ExitCode;
use std::time::{Duration, Instant};

use crate::cli::{self, CliCommand};
use crate::network::dns::resolve;
use crate::network::tcp::{self, ConnectionStatus};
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

        Ok(CliCommand::Check {
            host,
            port,
            timeout_ms,
        }) => {
            // DNS Resolution
            let resolution = match resolve(host.as_str()) {
                Ok(resolution) => resolution,
                Err(error) => {
                    eprintln!("{}", error);
                    return ExitCode::FAILURE;
                }
            };

            let timeout = Duration::from_millis(timeout_ms);
            let start = Instant::now();

            let mut results = Vec::new();

            for ip in resolution.addresses {
                // let remaining = match timeout.checked_sub(start.elapsed()) {
                //     Some(remaining) if !remaining.is_zero() => remaining,
                //     _ => {
                //         results.push(tcp::ConnectionResult {
                //             address: std::net::SocketAddr::new(ip, port),
                //             status: tcp::ConnectionStatus::Skipped,
                //         });
                //         continue;
                //     }
                // };

                let result = tcp::check_connection(ip, port, timeout);
                results.push(result);
            }

            output::print_tcp_check(host.as_str(), &results, start.elapsed(), port);

            let has_connected = results
                .iter()
                .any(|conn| matches!(conn.status, ConnectionStatus::Connected(_)));

            if has_connected {
                ExitCode::SUCCESS
            } else {
                ExitCode::FAILURE
            }
        }

        Err(error) => {
            output::print_error(&error);
            ExitCode::from(2)
        }
    }
}
