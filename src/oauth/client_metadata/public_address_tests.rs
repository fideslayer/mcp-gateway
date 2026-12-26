use std::net::IpAddr;

use super::public_address::is_public_address;

fn ip(value: &str) -> IpAddr {
    value.parse().unwrap()
}

#[test]
fn accepts_public_addresses() {
    for value in [
        "93.184.216.34",
        "2606:2800:220:1:248:1893:25c8:1946",
        "::ffff:93.184.216.34",
        "64:ff9b::5db8:d822",
    ] {
        assert!(is_public_address(ip(value)), "{value}");
    }
}

#[test]
fn rejects_loopback_private_shared_and_reserved_addresses() {
    for value in [
        "0.0.0.0",
        "127.0.0.1",
        "10.1.2.3",
        "172.16.0.1",
        "192.168.1.1",
        "169.254.169.254",
        "100.64.0.1",
        "192.0.2.1",
        "224.0.0.1",
        "255.255.255.255",
        "::",
        "::1",
        "fc00::1",
        "fe80::1",
        "ff02::1",
        "2001:db8::1",
        "2002::1",
        "::ffff:127.0.0.1",
        "::ffff:10.0.0.1",
        "64:ff9b::7f00:1",
        "64:ff9b::a9fe:a9fe",
        "64:ff9b::a00:1",
        "64:ff9b::",
        "64:ff9b:1::808:808",
        "64:ff9b:1::1",
    ] {
        assert!(!is_public_address(ip(value)), "{value}");
    }
}
