use std::collections::HashSet;
use std::fmt;
use std::net::{IpAddr, SocketAddr, ToSocketAddrs};
use std::time::Duration;
use std::time::Instant;

#[derive(Debug)]
pub(crate) struct DnsResolution {
    pub(crate) target: String,
    pub(crate) addresses: Vec<IpAddr>,
    pub(crate) duration: Option<Duration>,
}

#[derive(Debug)]
pub(crate) enum DnsError {
    Resolver(std::io::Error),
    NoAddresses,
}

impl fmt::Display for DnsError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Resolver(error) => write!(f, "DNS resolver error: {error}"),
            Self::NoAddresses => write!(f, "DNS lookup returned no addresses"),
        }
    }
}

impl std::error::Error for DnsError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            Self::Resolver(error) => Some(error),
            Self::NoAddresses => None,
        }
    }
}

pub(crate) fn resolve(host: &str) -> Result<DnsResolution, DnsError> {
    // IP is literal
    if let Ok(ip) = host.parse::<IpAddr>() {
        // if ip is literal just return to the function and not proceed the dns resolution
        return Ok(DnsResolution {
            target: host.to_owned(),
            addresses: vec![ip],
            duration: None,
        });
    }

    // IP is not literal
    // start processing dns resolution
    let start = Instant::now();
    let socket_addresses = (host, 0).to_socket_addrs().map_err(DnsError::Resolver)?;

    // DEDUPLICATION
    let addresses = deduplicate_addresses(socket_addresses);

    let duration = start.elapsed();
    // this will return if lookup is success but ip not found
    if addresses.is_empty() {
        return Err(DnsError::NoAddresses);
    }

    Ok(DnsResolution {
        target: host.to_owned(),
        addresses,
        duration: Some(duration),
    })
}

fn deduplicate_addresses(addr: impl Iterator<Item = SocketAddr>) -> Vec<IpAddr> {
    let mut seen = HashSet::new();
    let mut addresses = Vec::new();

    for socket_address in addr {
        let ip = socket_address.ip();
        // true if ip is not present in `seen`
        if seen.insert(ip) {
            addresses.push(ip);
        }
    }

    addresses
}

#[cfg(test)]
mod tests {
    use super::{DnsError, resolve};
    use std::net::IpAddr;
    use std::str::FromStr;

    #[test]
    fn resolves_ipv4_literal_without_lookup() {
        let resolution = resolve("192.0.2.1").expect("IP literal should resolve directly");

        assert_eq!(resolution.target, "192.0.2.1");
        assert_eq!(
            resolution.addresses,
            vec![IpAddr::from_str("192.0.2.1").unwrap()]
        );
        assert_eq!(resolution.duration, None);
    }

    #[test]
    fn resolves_ipv6_literal_without_lookup() {
        let resolution = resolve("2001:db8::1").expect("IP literal should resolve directly");

        assert_eq!(resolution.target, "2001:db8::1");
        assert_eq!(
            resolution.addresses,
            vec![IpAddr::from_str("2001:db8::1").unwrap()]
        );
        assert_eq!(resolution.duration, None);
    }

    #[test]
    fn no_addresses_error_has_display_message() {
        let error = DnsError::NoAddresses;

        assert_eq!(error.to_string(), "DNS lookup returned no addresses");
    }
    #[test]
    fn deduplicates_socket_addresses() {
        use super::deduplicate_addresses;
        use std::net::SocketAddr;

        let addresses = vec![
            SocketAddr::from(([192, 0, 2, 1], 0)),
            SocketAddr::from(([192, 0, 2, 2], 0)),
            SocketAddr::from(([192, 0, 2, 1], 0)),
            SocketAddr::from(([192, 0, 2, 3], 0)),
            SocketAddr::from(([192, 0, 2, 2], 0)),
        ];

        let result = deduplicate_addresses(addresses.into_iter());

        assert_eq!(result.len(), 3);
        assert_eq!(
            result,
            vec![
                IpAddr::from([192, 0, 2, 1]),
                IpAddr::from([192, 0, 2, 2]),
                IpAddr::from([192, 0, 2, 3]),
            ]
        );
    }
}
