use std::net::IpAddr;
use std::time::Duration;

#[derive(Debug)]
pub(crate) struct DnsResolution {
    pub(crate) target: String,
    pub(crate) addresses: Vec<IpAddr>,
    pub(crate) duration: Option<Duration>,
}
