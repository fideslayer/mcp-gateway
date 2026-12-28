use std::net::{IpAddr, Ipv4Addr, Ipv6Addr, SocketAddr};

use ipnet::{Ipv4Net, Ipv6Net};

use super::MetadataError;

/// Ranges that are not public. Every other address is public.
const BLOCKED_V4: &[&str] = &[
    "0.0.0.0/8",
    "10.0.0.0/8",
    "100.64.0.0/10",
    "127.0.0.0/8",
    "169.254.0.0/16",
    "172.16.0.0/12",
    "192.0.0.0/24",
    "192.0.2.0/24",
    "192.168.0.0/16",
    "198.18.0.0/15",
    "198.51.100.0/24",
    "203.0.113.0/24",
    "224.0.0.0/4",
    "240.0.0.0/4",
];
const BLOCKED_V6: &[&str] = &[
    "::/128",
    "::1/128",
    "ff00::/8",
    "fc00::/7",
    "fe80::/10",
    "2001:db8::/32",
    "2002::/16",
    // NAT64 local-use prefix (RFC 8215). It is not globally routable, so refuse all of it.
    "64:ff9b:1::/48",
];

/// False for loopback, private, link-local, shared (CGNAT), documentation, multicast and reserved
/// addresses. The metadata fetch connects only to addresses that pass this check.
pub(super) fn is_public_address(ip: IpAddr) -> bool {
    match ip {
        IpAddr::V4(v4) => is_public_v4(v4),
        IpAddr::V6(v6) => match v6.to_ipv4().or_else(|| nat64_embedded_v4(v6)) {
            Some(v4) => is_public_v4(v4),
            None => is_public_v6(v6),
        },
    }
}

/// The NAT64 well-known prefix 64:ff9b::/96 (RFC 6052) carries the IPv4 address in the last 32
/// bits, so it is public only when that IPv4 address is.
fn nat64_embedded_v4(ip: Ipv6Addr) -> Option<Ipv4Addr> {
    let segments = ip.segments();
    let is_well_known =
        segments[0] == 0x0064 && segments[1] == 0xff9b && segments[2..6] == [0, 0, 0, 0];
    is_well_known.then(|| {
        let octets = ip.octets();
        Ipv4Addr::new(octets[12], octets[13], octets[14], octets[15])
    })
}

fn is_public_v4(ip: Ipv4Addr) -> bool {
    !BLOCKED_V4.iter().any(|cidr| {
        cidr.parse::<Ipv4Net>()
            .expect("BLOCKED_V4 holds valid CIDR ranges")
            .contains(&ip)
    })
}

fn is_public_v6(ip: Ipv6Addr) -> bool {
    !BLOCKED_V6.iter().any(|cidr| {
        cidr.parse::<Ipv6Net>()
            .expect("BLOCKED_V6 holds valid CIDR ranges")
            .contains(&ip)
    })
}

/// Every resolved address must be public, or the host is refused.
pub(super) async fn public_addresses(
    host: &str,
    port: u16,
) -> Result<Vec<SocketAddr>, MetadataError> {
    let addresses: Vec<SocketAddr> = tokio::net::lookup_host((host, port))
        .await
        .map_err(|_| MetadataError::Lookup)?
        .collect();
    if addresses.is_empty() {
        return Err(MetadataError::Lookup);
    }
    if addresses
        .iter()
        .all(|address| is_public_address(address.ip()))
    {
        Ok(addresses)
    } else {
        Err(MetadataError::NotPublic)
    }
}
