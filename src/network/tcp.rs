use std::fmt;
use std::net::TcpStream;
use std::net::{IpAddr, SocketAddr};
use std::time::Duration;
use std::time::Instant;

#[derive(Debug)]
pub(crate) enum TcpError {
    Connection(std::io::Error),
}
#[derive(Debug)]
pub(crate) struct ConnectionResult {
    pub(crate) address: SocketAddr,
    pub(crate) status: ConnectionStatus,
}
#[derive(Debug)]
pub(crate) enum ConnectionStatus {
    Connected(Duration),
    Failed(TcpError),
    Skipped,
}
impl fmt::Display for TcpError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Connection(error) => write!(f, "TCP Connection error: {error}"),
        }
    }
}
impl std::error::Error for TcpError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            Self::Connection(error) => Some(error),
        }
    }
}

pub(crate) fn check_connection(ip: IpAddr, port: u16, timeout: Duration) -> ConnectionResult {
    let address = SocketAddr::new(ip, port);
    let start = Instant::now();
    let connect = TcpStream::connect_timeout(&address, timeout);
    let status = match connect {
        Ok(_) => ConnectionStatus::Connected(start.elapsed()),
        Err(error) => ConnectionStatus::Failed(TcpError::Connection(error)),
    };

    ConnectionResult { address, status }
}
