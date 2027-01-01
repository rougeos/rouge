//! What a call to a source that failed was.

use crate::flatpak::Error;
use crate::wire::Reason;

/// Whether the machine has no way out: no default route, IPv4 or IPv6.
pub fn is_offline() -> bool {
    let read = |p| std::fs::read_to_string(p).unwrap_or_default();
    !has_way_out(&read("/proc/net/route"), &read("/proc/net/ipv6_route"))
}

fn has_way_out(v4: &str, v6: &str) -> bool {
    // Up (1) and not a refusal (0x200).
    let is_open = |flags: Option<&&str>| flags.and_then(|f| u32::from_str_radix(f, 16).ok()).is_some_and(|f| f & 0x201 == 1);
    let v4 = v4.lines().skip(1).any(|l| {
        let f: Vec<&str> = l.split_whitespace().collect();
        f.get(1) == Some(&"00000000") && f.get(7) == Some(&"00000000") && f[0] != "lo" && is_open(f.get(3))
    });
    let v6 = v6.lines().any(|l| {
        let f: Vec<&str> = l.split_whitespace().collect();
        f.len() == 10 && f[0].bytes().all(|b| b == b'0') && f[1] == "00" && f[9] != "lo" && is_open(f.get(8))
    });
    v4 || v6
}

/// The network failed, or the source did.
pub fn of_network(is_offline: impl FnOnce() -> bool) -> Reason {
    if is_offline() {
        Reason::Offline
    } else {
        Reason::SourceDown
    }
}

/// What the library's failure was. `is_offline` is asked only when the
/// network failed: a source on this machine needs none.
pub fn reason(e: &Error, is_offline: impl FnOnce() -> bool) -> Reason {
    const NOT_FOUND: i32 = 1;
    const NO_SPACE: i32 = 12;
    match (e.domain.as_str(), e.code) {
        ("flatpak-error-quark", 12) | ("OstreeGpgError", _) => Reason::BadSignature,
        ("flatpak-error-quark", 18) | ("g-io-error-quark", NO_SPACE) => Reason::NoRoom,
        // A server answered: there is a network.
        ("g-io-error-quark", _) if e.message.contains("Server returned ") => Reason::SourceDown,
        // What came was not published under the name that the source has
        // (its collection): both libraries say it in these words only.
        ("flatpak-error-quark", 11) | ("g-io-error-quark", 0) if is_of_collection(&e.message) => Reason::BadSignature,
        ("g-io-error-quark", code) if is_of_network(code, &e.message) => of_network(is_offline),
        // No list where the source should have one.
        ("g-io-error-quark", NOT_FOUND) if e.message.contains("no summary found") => Reason::SourceDown,
        _ => Reason::Failed,
    }
}

/// A build, or a list, that was not published for the source's collection.
fn is_of_collection(message: &str) -> bool {
    message.contains("collection ID ") && (message.contains("binding") || message.contains("in summary"))
}

/// GIO's own codes for a connection, or the words with which Flatpak and
/// ostree report one that failed.
fn is_of_network(code: i32, message: &str) -> bool {
    // TIMED_OUT, HOST_NOT_FOUND, PARTIAL_INPUT; HOST_UNREACHABLE,
    // NETWORK_UNREACHABLE, CONNECTION_REFUSED, the four of a proxy,
    // CONNECTION_CLOSED, NOT_CONNECTED.
    matches!(code, 24 | 28 | 34 | 37..=45) || message.contains("While fetching ")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_ways_out_are_read() {
        const HEAD: &str = "Iface\tDestination\tGateway \tFlags\tRefCnt\tUse\tMetric\tMask\t\tMTU\tWindow\tIRTT\n";
        let v4 = |line: &str| has_way_out(&format!("{HEAD}{line}\n"), "");
        assert!(v4("enp1s0\t00000000\t0100A8C0\t0003\t0\t0\t100\t00000000\t0\t0\t0"));
        assert!(!v4("enp1s0\t0000A8C0\t00000000\t0001\t0\t0\t100\t00FFFFFF\t0\t0\t0"), "the local network alone");
        assert!(!v4("enp1s0\t00000000\t0100A8C0\t0002\t0\t0\t100\t00000000\t0\t0\t0"), "down");
        assert!(!v4("*\t00000000\t00000000\t0200\t0\t0\t0\t00000000\t0\t0\t0"), "refused");
        let zero = "0".repeat(32);
        let v6 = |flags: &str, name: &str, dest: &str, len: &str| {
            has_way_out(HEAD, &format!("{dest} {len} {zero} 00 {zero} 00000400 00000001 00000000 {flags} {name}\n"))
        };
        assert!(v6("00000003", "enp1s0", &zero, "00"));
        assert!(!v6("00200200", "lo", &zero, "00"), "the kernel's own refusal");
        assert!(!v6("00000001", "enp1s0", "fe800000000000000000000000000000", "40"));
        assert!(!has_way_out("", ""));
    }

    #[test]
    fn failures_have_their_reasons() {
        let e = |domain: &str, code, message: &str| Error { domain: domain.into(), code, message: message.into() };
        let of = |error: &Error, offline| reason(error, || offline);
        for code in [24, 28, 34, 37, 38, 39, 40, 43, 44, 45] {
            let error = e("g-io-error-quark", code, "x");
            assert_eq!((of(&error, false), of(&error, true)), (Reason::SourceDown, Reason::Offline), "{code}");
        }
        assert_eq!(of(&e("g-io-error-quark", 0, "While fetching https://x.example/summary: 500"), false), Reason::SourceDown);
        assert_eq!(of(&e("g-io-error-quark", 0, "Server returned status 500"), true), Reason::SourceDown);
        assert_eq!(of(&e("g-io-error-quark", 0, "fsync failed"), false), Reason::Failed);
        assert_eq!(of(&e("g-io-error-quark", 1, "GPG verification enabled, but no summary found (check that the configured URL in remote config is correct)"), false), Reason::SourceDown);
        assert_eq!(of(&e("g-io-error-quark", 1, "x"), false), Reason::Failed);
        assert_eq!(of(&e("g-io-error-quark", 12, "No space"), true), Reason::NoRoom);
        assert_eq!(of(&e("flatpak-error-quark", 18, "x"), true), Reason::NoRoom);
        assert_eq!(of(&e("flatpak-error-quark", 12, "x"), true), Reason::BadSignature);
        assert_eq!(of(&e("OstreeGpgError", 0, "x"), true), Reason::BadSignature);
        for (domain, code, message) in [
            ("g-io-error-quark", 0, "While pulling x: Commit a: Commit has collection ID \u{2018}\u{2019} in collection binding metadata"),
            ("g-io-error-quark", 0, "Commit a: Expected commit metadata to have collection ID binding information, found none"),
            ("flatpak-error-quark", 11, "Configured collection ID \u{2018}a.b\u{2019} not in binding metadata"),
            ("flatpak-error-quark", 11, "Configured collection ID \u{2018}a.b\u{2019} not in summary file"),
        ] {
            assert_eq!(of(&e(domain, code, message), false), Reason::BadSignature, "{message}");
        }
        assert_eq!(of(&e("g-io-error-quark", 0, "Invalid collection ID a b"), false), Reason::Failed);
        assert_eq!(of(&e("g-io-error-quark", 0, "Server returned status 503: no collection ID here"), false), Reason::SourceDown);
        assert_eq!(of(&e("flatpak-error-quark", 11, "Summary has invalid or corrupted data"), false), Reason::Failed);
        assert_eq!(of(&e("flatpak-error-quark", 1, "x"), true), Reason::Failed);
    }
}
