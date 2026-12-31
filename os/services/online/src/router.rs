// SPDX-License-Identifier: GPL-3.0-only
//! Which of the cards have a router that does not answer, as the kernel's own
//! tables say (specs/42-networks.md, section 2.2). Nothing is sent, and no
//! socket is opened: it is read what came of what others sent.

use std::net::Ipv4Addr;

/// A route through a router, in /proc/self/net/route.
const IS_GATEWAY: u32 = 0x2;
/// The address has a hardware address, in /proc/self/net/arp.
const IS_COMPLETE: u32 = 0x2;
/// Most cards that are named.
const MOST: usize = 16;

fn hex(text: &str) -> Option<u32> {
    u32::from_str_radix(text.strip_prefix("0x").unwrap_or(text), 16).ok()
}

/// Whether a name is one that the caller takes.
fn is_name(name: &str) -> bool {
    (1..=15).contains(&name.len()) && name != "." && name != ".." && name.bytes().all(|b| b.is_ascii_alphanumeric() || b"._-".contains(&b))
}

/// `routers`, and after it a word for each card with a default router that the
/// kernel has an entry for: `NAME=answers` where it has found the hardware
/// address of one, `NAME=silent` where it has looked in vain. A router that was
/// never looked for is not named.
pub fn line(route: &str, arp: &str) -> String {
    let entries: Vec<(Ipv4Addr, &str, bool)> = arp
        .lines()
        .filter_map(|l| {
            let f: Vec<&str> = l.split_whitespace().collect();
            Some((f.first()?.parse().ok()?, *f.get(5)?, hex(f.get(2)?)? & IS_COMPLETE != 0))
        })
        .collect();
    // Each card with whether one of its routers has answered.
    let mut cards: Vec<(&str, bool)> = Vec::new();
    for l in route.lines() {
        let f: Vec<&str> = l.split_whitespace().collect();
        let (Some(name), Some(to), Some(by), Some(flags), Some(mask)) = (f.first(), f.get(1), f.get(2), f.get(3), f.get(7)) else {
            continue;
        };
        if !is_name(name) || hex(to) != Some(0) || hex(mask) != Some(0) || hex(flags).is_none_or(|f| f & IS_GATEWAY == 0) {
            continue;
        }
        // The kernel writes the address as the number that its bytes make.
        let Some(router) = hex(by).map(|by| Ipv4Addr::from(by.to_ne_bytes())) else { continue };
        let Some(&(.., is_there)) = entries.iter().find(|e| e.0 == router && e.1 == *name) else { continue };
        match cards.iter_mut().find(|c| c.0 == *name) {
            Some(card) => card.1 |= is_there,
            None => cards.push((name, is_there)),
        }
    }
    let mut line = String::from("routers");
    for (name, is_there) in cards.iter().take(MOST) {
        line.push(' ');
        line.push_str(name);
        line.push_str(if *is_there { "=answers" } else { "=silent" });
    }
    line
}

#[cfg(test)]
mod tests {
    use super::*;

    const HEAD: &str = "Iface\tDestination\tGateway\tFlags\tRefCnt\tUse\tMetric\tMask\tMTU\tWindow\tIRTT\n";

    fn route(name: &str, to: &str, by: Ipv4Addr, flags: &str) -> String {
        format!("{name}\t{to}\t{:08X}\t{flags}\t0\t0\t100\t{to}\t0\t0\t0\n", u32::from_ne_bytes(by.octets()))
    }

    fn entry(address: &str, flags: &str, name: &str) -> String {
        format!("{address}   0x1         {flags}         00:00:00:00:00:00     *        {name}\n")
    }

    #[test]
    fn a_router_is_silent_when_it_was_asked_for_in_vain() {
        let router = Ipv4Addr::new(10, 0, 0, 1);
        let routes = format!("{HEAD}{}{}", route("enp1s0", "00000000", router, "0003"), route("enp1s0", "0000000A", Ipv4Addr::UNSPECIFIED, "0001"));
        let line = |arp: String| line(&routes, &format!("IP address HW type Flags HW address Mask Device\n{arp}"));
        assert_eq!(line(entry("10.0.0.1", "0x0", "enp1s0")), "routers enp1s0=silent");
        assert_eq!(line(entry("10.0.0.1", "0x2", "enp1s0")), "routers enp1s0=answers");
        // Never looked for, another computer's entry, the same router elsewhere.
        assert_eq!(line(String::new()), "routers");
        assert_eq!(line(entry("10.0.0.7", "0x0", "enp1s0")), "routers");
        assert_eq!(line(entry("10.0.0.1", "0x0", "enp2s0")), "routers");
    }

    #[test]
    fn one_router_that_answers_is_enough_and_each_card_is_its_own() {
        let (one, two) = (Ipv4Addr::new(10, 0, 0, 1), Ipv4Addr::new(10, 0, 0, 2));
        let routes = format!("{HEAD}{}{}{}", route("a", "00000000", one, "0003"), route("a", "00000000", two, "0003"), route("b", "00000000", one, "0003"));
        let arp = [entry("10.0.0.1", "0x0", "a"), entry("10.0.0.2", "0x2", "a"), entry("10.0.0.1", "0x0", "b")].concat();
        assert_eq!(line(&routes, &arp), "routers a=answers b=silent");
        assert_eq!(line("junk\n\n", "junk"), "routers");
        let odd = route("a:1", "00000000", one, "0003");
        assert_eq!(line(&odd, &entry("10.0.0.1", "0x0", "a:1")), "routers");
    }
}
