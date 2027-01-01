//! An `https:` address, parsed once: the host it names and what is asked of it. Anything unusual is
//! no address.
use std::net::{IpAddr, Ipv4Addr, Ipv6Addr};

/// Names under these are of this machine or of the network it is on.
const LOCAL: [&str; 4] = ["local", "localhost", "home.arpa", "internal"];

#[derive(Debug, PartialEq)]
pub enum Host {
    /// Two labels or more, in small letters.
    Name(String),
    Ip(IpAddr),
}

#[derive(Debug, PartialEq)]
pub struct Url {
    pub host: Host,
    /// The path and query, printable ASCII, from its `/`.
    pub target: String,
}

/// What follows `https:`.
pub fn parse(rest: &str) -> Option<Url> {
    let rest = rest.strip_prefix("//")?;
    // Nothing a second reading could take apart differently: no space, control character,
    // backslash or letter outside ASCII, in the host or after it.
    if !rest.bytes().all(|b| b.is_ascii_graphic() && b != b'\\') {
        return None;
    }
    let rest = rest.split_once('#').map_or(rest, |(before, _)| before);
    let (authority, after) = rest.split_at(rest.find(['/', '?']).unwrap_or(rest.len()));
    if authority.contains(['@', '%']) {
        return None;
    }
    let (host, port) = match authority.strip_prefix('[') {
        Some(inside) => {
            let (address, port) = inside.split_once(']')?;
            (Host::Ip(address.parse::<Ipv6Addr>().ok()?.into()), port)
        }
        None => {
            let (name, port) = authority.split_at(authority.find(':').unwrap_or(authority.len()));
            (named(name)?, port)
        }
    };
    if !matches!(port, "" | ":443") {
        return None;
    }
    let target = if after.starts_with('/') { after.to_string() } else { format!("/{after}") };
    Some(Url { host, target })
}

/// A name, or a number in its plain form.
fn named(name: &str) -> Option<Host> {
    let name = name.to_ascii_lowercase();
    let is_label = |l: &str| {
        let is_within = l.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'-' || b == b'_');
        !l.is_empty() && l.len() <= 63 && is_within && !l.starts_with('-') && !l.ends_with('-')
    };
    if name.len() > 253 || !name.split('.').all(is_label) {
        return None;
    }
    // A host whose last label is a number is a numeric one to some reader: only the plain form.
    let last = name.rsplit('.').next()?;
    if last.bytes().all(|b| b.is_ascii_digit()) || last.starts_with("0x") {
        return name.parse::<Ipv4Addr>().ok().map(|ip| Host::Ip(ip.into()));
    }
    let is_under = |suffix: &str| name == suffix || name.strip_suffix(suffix).is_some_and(|before| before.ends_with('.'));
    (name.contains('.') && !LOCAL.into_iter().any(is_under)).then_some(Host::Name(name))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn is(rest: &str, host: &str, target: &str) {
        let host = host.parse().map_or_else(|_| Host::Name(host.into()), Host::Ip);
        assert_eq!(parse(rest), Some(Url { host, target: target.into() }), "{rest}");
    }

    #[test]
    fn a_name_or_a_plain_number_and_what_is_asked() {
        is("//i.scdn.co/image/ab67", "i.scdn.co", "/image/ab67");
        is("//I.SCDN.CO:443/a?b=1&c=%20#frag", "i.scdn.co", "/a?b=1&c=%20");
        is("//a.example", "a.example", "/");
        is("//a.example?q", "a.example", "/?q");
        is("//93.184.216.34/x", "93.184.216.34", "/x");
        is("//[2606:4700::1]:443/x", "2606:4700::1", "/x");
        is("//[2606:4700::1]", "2606:4700::1", "/");
        is("//notlocal.example/a@b:80", "notlocal.example", "/a@b:80");
        is("//mylocalhost.example", "mylocalhost.example", "/");
    }

    #[test]
    fn what_is_refused() {
        for no in [
            "", "/", "//", "///a", "a.example", "/a.example", "//a.example:80/", "//a.example:8443/", "//a.example:/", "//a.example:0443/", "//a.example:443x",
            "//user@a.example/", "//user:pw@a.example/", "//@a.example/", "//a.example%2f@b.example/", "//a.example\\@b.example/", "//a.example\\x", "//a b.example/",
            "//a.example/a b", "//a.example/\u{e9}", "//\u{e9}.example/", "//a.example/\r\nX: y", "//a.example./", "//a..example/", "//.a.example/",
            // One label.
            "//router/", "//localhost/", "//a/",
            // A label that begins or ends with a hyphen.
            "//-a.example/", "//a-.example/", "//a.-example/", "//a.example-/",
            // Under a local suffix.
            "//printer.local/", "//PRINTER.LOCAL/", "//a.localhost/", "//x.home.arpa/", "//home.arpa/", "//db.internal/",
            // A number in any other form.
            "//127.1/", "//127.0.1/", "//2130706433/", "//0x7f000001/", "//017700000001/", "//127.000.000.001/", "//192.168.0x1.1/", "//1.2.3.4.5/", "//a.example.7/",
            // A zone, and what is not an address in brackets.
            "//[fe80::1%25eth0]/", "//[fe80::1%eth0]/", "//[a.example]/", "//[::1/", "//[::1]x/", "//[::1]:80/", "//[127.0.0.1]/", "//::1/",
        ] {
            assert_eq!(parse(no), None, "{no:?}");
        }
    }
}
