//! Which addresses are of the public internet, by what is allowed, in binary form.
use std::net::{IpAddr, Ipv4Addr, Ipv6Addr};

pub fn is_public(ip: IpAddr) -> bool {
    match ip {
        IpAddr::V4(ip) => is_public4(ip),
        IpAddr::V6(ip) => is_public6(ip),
    }
}

/// Unicast, less every block of the IANA special-purpose registry.
const SPECIAL4: [(Ipv4Addr, u32); 17] = [
    (Ipv4Addr::new(0, 0, 0, 0), 8),
    (Ipv4Addr::new(10, 0, 0, 0), 8),
    (Ipv4Addr::new(100, 64, 0, 0), 10),
    (Ipv4Addr::new(127, 0, 0, 0), 8),
    (Ipv4Addr::new(169, 254, 0, 0), 16),
    (Ipv4Addr::new(172, 16, 0, 0), 12),
    (Ipv4Addr::new(192, 0, 0, 0), 24),
    (Ipv4Addr::new(192, 0, 2, 0), 24),
    (Ipv4Addr::new(192, 31, 196, 0), 24),
    (Ipv4Addr::new(192, 52, 193, 0), 24),
    (Ipv4Addr::new(192, 88, 99, 0), 24),
    (Ipv4Addr::new(192, 168, 0, 0), 16),
    (Ipv4Addr::new(192, 175, 48, 0), 24),
    (Ipv4Addr::new(198, 18, 0, 0), 15),
    (Ipv4Addr::new(198, 51, 100, 0), 24),
    (Ipv4Addr::new(203, 0, 113, 0), 24),
    // Multicast, reserved and the broadcast address.
    (Ipv4Addr::new(224, 0, 0, 0), 3),
];

fn is_public4(ip: Ipv4Addr) -> bool {
    !SPECIAL4.iter().any(|(block, bits)| (ip.to_bits() ^ block.to_bits()) >> (32 - bits) == 0)
}

/// Global unicast (`2000::/3`), less the special blocks in it. So no form that carries an IPv4
/// address passes.
const SPECIAL6: [(Ipv6Addr, u32); 5] = [
    (Ipv6Addr::new(0x2001, 0, 0, 0, 0, 0, 0, 0), 23),
    (Ipv6Addr::new(0x2001, 0xdb8, 0, 0, 0, 0, 0, 0), 32),
    (Ipv6Addr::new(0x2002, 0, 0, 0, 0, 0, 0, 0), 16),
    (Ipv6Addr::new(0x2620, 0x4f, 0x8000, 0, 0, 0, 0, 0), 48),
    (Ipv6Addr::new(0x3fff, 0, 0, 0, 0, 0, 0, 0), 20),
];

fn is_public6(ip: Ipv6Addr) -> bool {
    let is_in = |block: Ipv6Addr, bits: u32| (ip.to_bits() ^ block.to_bits()) >> (128 - bits) == 0;
    is_in(Ipv6Addr::new(0x2000, 0, 0, 0, 0, 0, 0, 0), 3) && !SPECIAL6.into_iter().any(|(block, bits)| is_in(block, bits))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn all(addresses: &[&str], is: bool) {
        for address in addresses {
            assert_eq!(is_public(address.parse().unwrap()), is, "{address}");
        }
    }

    #[test]
    fn every_special_block_and_its_edges() {
        all(
            &[
                "0.0.0.0", "0.255.255.255", "10.0.0.0", "10.255.255.255", "100.64.0.0", "100.127.255.255", "127.0.0.1", "127.255.255.255", "169.254.0.0",
                "169.254.169.254", "169.254.255.255", "172.16.0.0", "172.31.255.255", "192.0.0.0", "192.0.0.255", "192.0.2.0", "192.0.2.255", "192.31.196.1",
                "192.52.193.1", "192.88.99.1", "192.168.0.0", "192.168.255.255", "192.175.48.1", "198.18.0.0", "198.19.255.255", "198.51.100.0",
                "198.51.100.255", "203.0.113.0", "203.0.113.255", "224.0.0.1", "239.255.255.255", "240.0.0.0", "255.255.255.255",
            ],
            false,
        );
        all(
            &[
                "1.0.0.0", "9.255.255.255", "11.0.0.0", "100.63.255.255", "100.128.0.0", "126.255.255.255", "128.0.0.0", "169.253.255.255", "169.255.0.0",
                "172.15.255.255", "172.32.0.0", "192.0.1.0", "192.0.3.0", "192.167.255.255", "192.169.0.0", "198.17.255.255", "198.20.0.0", "198.51.99.255",
                "198.51.101.0", "203.0.112.255", "203.0.114.0", "223.255.255.255", "93.184.216.34", "8.8.8.8",
            ],
            true,
        );
    }

    #[test]
    fn only_global_unicast_of_ipv6() {
        all(
            &[
                "::", "::1", "::ffff:127.0.0.1", "::ffff:8.8.8.8", "::8.8.8.8", "64:ff9b::808:808", "64:ff9b:1::1", "100::1", "1fff:ffff::", "4000::", "fc00::1",
                "fd12:3456::1", "fe80::1", "fec0::1", "ff02::1", "ff0e::1", "2001::", "2001:0:4136:e378::1", "2001:1ff:ffff::", "2001:db8::", "2001:db8:ffff::",
                "2002::", "2002:7f00:1::", "2002:ffff::", "2620:4f:8000::", "2620:4f:8000:ffff::1", "3fff::", "3fff:fff::",
            ],
            false,
        );
        all(&["2000::", "2001:200::", "2001:db7:ffff::", "2001:db9::", "2003::", "2620:4f:7fff::1", "2620:4f:8001::", "2606:4700::1", "2a00:1450::1", "3ffe::", "3fff:1000::"], true);
    }
}
