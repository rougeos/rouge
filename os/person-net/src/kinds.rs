//! The three ways a program asks a home network who is there, for the relay
//! (relay.rs): what is a question, what is an answer. No files, no sockets.
//!
//! What an app says is not sent on. The few parts that matter are read,
//! checked, and written into a question of ours.

use std::net::{IpAddr, Ipv4Addr, Ipv6Addr};

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Kind {
    /// Names and services under `.local` (RFC 6762).
    Mdns,
    /// The search of UPnP: players, TVs.
    Ssdp,
    /// WS-Discovery: printers, scanners, cameras.
    Wsd,
}

/// How many names of one mDNS question are looked at. The rest is left out.
const NAMES: u16 = 8;
/// What may be asked of a name: A, PTR, TXT, AAAA, SRV, everything.
const ASKED: [u16; 6] = [1, 12, 16, 28, 33, 255];

impl Kind {
    pub fn port(self) -> u16 {
        match self {
            Kind::Mdns => 5353,
            Kind::Ssdp => 1900,
            Kind::Wsd => 3702,
        }
    }

    pub fn group(self, six: bool) -> IpAddr {
        match (self, six) {
            (Kind::Mdns, false) => Ipv4Addr::new(224, 0, 0, 251).into(),
            (Kind::Mdns, true) => Ipv6Addr::new(0xff02, 0, 0, 0, 0, 0, 0, 0xfb).into(),
            (_, false) => Ipv4Addr::new(239, 255, 255, 250).into(),
            (_, true) => Ipv6Addr::new(0xff02, 0, 0, 0, 0, 0, 0, 0xc).into(),
        }
    }

    /// The question to send for what an app said, if that is one. `to_all`:
    /// the answer is wanted by all, not by a port of the app's own.
    pub fn question(self, said: &[u8], six: bool, to_all: bool) -> Option<Vec<u8>> {
        match self {
            Kind::Mdns => mdns(said, to_all),
            Kind::Ssdp => ssdp(std::str::from_utf8(said).ok()?, six),
            Kind::Wsd => wsd(std::str::from_utf8(said).ok()?),
        }
    }

    /// Whether what came from home, from this port there, is an answer: to all,
    /// or to one who asked. Nothing is both an answer and a question.
    pub fn answers(self, said: &[u8], port: u16, to_all: bool) -> bool {
        match (self, to_all) {
            // From mDNS's own port and no other (RFC 6762, 6), with at least
            // one record. The others answer from any port.
            (Kind::Mdns, _) => port == self.port() && said.len() > 12 && said[2] & 0xf8 == 0x80 && said[6..8] != [0, 0],
            (Kind::Ssdp, true) => said.starts_with(b"NOTIFY * HTTP/1.1\r\n"),
            (Kind::Ssdp, false) => said.starts_with(b"HTTP/1.1 200 "),
            (Kind::Wsd, true) => does(&String::from_utf8_lossy(said), &["Hello", "Bye"]).is_some(),
            (Kind::Wsd, false) => does(&String::from_utf8_lossy(said), &["ProbeMatches"]).is_some(),
        }
    }
}

fn mdns(said: &[u8], to_all: bool) -> Option<Vec<u8>> {
    let head = said.get(..12)?;
    // Not an answer, and the plain kind of question.
    if head[2] & 0xf8 != 0 {
        return None;
    }
    let mut ours = vec![0; 12];
    if !to_all {
        // The number by which the app knows its answer.
        ours[..2].copy_from_slice(&head[..2]);
    }
    let mut at = 12;
    for _ in 0..u16::from_be_bytes([head[4], head[5]]).min(NAMES) {
        let (name, end) = name(said, at)?;
        let what = said.get(end..end + 4)?;
        at = end + 4;
        if under_local(&name) && ASKED.contains(&u16::from_be_bytes([what[0], what[1]])) {
            ours.extend(name);
            // Its class is the internet's. The wish to be answered alone is
            // left out: that answer would go to this computer's own service.
            ours.extend([what[0], what[1], 0, 1]);
            ours[5] += 1;
        }
    }
    (ours[5] > 0).then_some(ours)
}

/// The name at `at`, written out, and where it ends there. A pointer may only
/// lead back, each further than the one before.
fn name(said: &[u8], mut at: usize) -> Option<(Vec<u8>, usize)> {
    let (mut whole, mut end, mut before) = (Vec::new(), None, at);
    loop {
        let n = *said.get(at)? as usize;
        match n {
            0 => {
                whole.push(0);
                return Some((whole, end.unwrap_or(at + 1)));
            }
            1..=63 => {
                whole.extend(said.get(at..at + 1 + n)?);
                at += 1 + n;
            }
            192.. => {
                end.get_or_insert(at + 2);
                at = (n & 63) << 8 | *said.get(at + 1)? as usize;
                if at >= before {
                    return None;
                }
                before = at;
            }
            _ => return None,
        }
        if whole.len() > 254 {
            return None;
        }
    }
}

/// Whether a name that is written out is one under `.local`, in letters.
fn under_local(name: &[u8]) -> bool {
    let (mut parts, mut at) = (Vec::new(), 0);
    while name[at] != 0 {
        let n = name[at] as usize;
        parts.push(&name[at + 1..at + 1 + n]);
        at += 1 + n;
    }
    parts.len() > 1
        && parts[parts.len() - 1].eq_ignore_ascii_case(b"local")
        && parts.iter().all(|p| std::str::from_utf8(p).is_ok_and(|p| !p.contains(char::is_control)))
}

fn ssdp(said: &str, six: bool) -> Option<Vec<u8>> {
    let mut lines = said.lines();
    if lines.next()? != "M-SEARCH * HTTP/1.1" {
        return None;
    }
    let what = lines.find_map(|l| l.split_once(':').filter(|(k, _)| k.trim().eq_ignore_ascii_case("ST")))?.1.trim();
    if what.is_empty() || what.len() > 128 || !what.bytes().all(|b| b.is_ascii_alphanumeric() || b":-._".contains(&b)) {
        return None;
    }
    let host = if six { "[FF02::C]" } else { "239.255.255.250" };
    // A device takes up to MX seconds over its answer.
    Some(format!("M-SEARCH * HTTP/1.1\r\nHOST: {host}:1900\r\nMAN: \"ssdp:discover\"\r\nMX: 2\r\nST: {what}\r\n\r\n").into())
}

/// The two versions of WS-Discovery that devices speak: its name, that of the
/// addressing in it, and whom a question to all is for.
const VERSIONS: [[&str; 3]; 2] = [
    [
        "http://schemas.xmlsoap.org/ws/2005/04/discovery",
        "http://schemas.xmlsoap.org/ws/2004/08/addressing",
        "urn:schemas-xmlsoap-org:ws:2005:04:discovery",
    ],
    [
        "http://docs.oasis-open.org/ws-dd/ns/discovery/2009/01",
        "http://www.w3.org/2005/08/addressing",
        "urn:docs-oasis-open-org:ws-dd:ns:discovery:2009:01",
    ],
];

/// The text of the first element of this name, whatever its prefix.
fn text<'a>(said: &'a str, name: &str) -> Option<&'a str> {
    said.split('<').skip(1).find_map(|e| {
        let (tag, text) = e.split_once('>')?;
        let whole = tag.split_ascii_whitespace().next()?;
        (whole.rsplit(':').next() == Some(name) && !whole.starts_with('/')).then_some(text.trim())
    })
}

/// The version of a message whose one action is among these.
fn does(said: &str, actions: &[&str]) -> Option<&'static [&'static str; 3]> {
    let action = text(said, "Action")?;
    VERSIONS.iter().find(|v| action.strip_prefix(v[0]).and_then(|a| a.strip_prefix('/')).is_some_and(|a| actions.contains(&a)))
}

/// Always a question for any device: of the app's, only the version and the
/// number by which it knows the answers are kept.
fn wsd(said: &str) -> Option<Vec<u8>> {
    let [discovery, addressing, all] = does(said, &["Probe"])?;
    let number = text(said, "MessageID")?;
    let digits = number.strip_prefix("urn:").unwrap_or(number).strip_prefix("uuid:")?;
    if digits.len() != 36 || !digits.bytes().all(|b| b.is_ascii_hexdigit() || b == b'-') {
        return None;
    }
    Some(
        format!(
            "<?xml version=\"1.0\" encoding=\"utf-8\"?><s:Envelope xmlns:s=\"http://www.w3.org/2003/05/soap-envelope\" \
             xmlns:a=\"{addressing}\" xmlns:d=\"{discovery}\"><s:Header><a:Action>{discovery}/Probe</a:Action>\
             <a:MessageID>{number}</a:MessageID><a:To>{all}</a:To></s:Header><s:Body><d:Probe/></s:Body></s:Envelope>"
        )
        .into(),
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A name as mDNS writes it.
    fn dns(name: &str) -> Vec<u8> {
        let mut all: Vec<u8> = name.split('.').flat_map(|p| [&[p.len() as u8], p.as_bytes()].concat()).collect();
        all.push(0);
        all
    }

    fn head(number: u16, flags: u16, asked: u16, answers: u16) -> Vec<u8> {
        [number, flags, asked, answers, 0, 0].map(u16::to_be_bytes).concat()
    }

    fn ask(names: &[(&str, u16)]) -> Vec<u8> {
        let mut q = head(0x1234, 0, names.len() as u16, 0);
        for (name, what) in names {
            q.extend(dns(name));
            q.extend([what.to_be_bytes(), [0x80, 1]].concat());
        }
        q
    }

    const CAST: &str = "_googlecast._tcp.local";

    #[test]
    fn an_mdns_question_is_written_anew() {
        // What the app knows already, and who it is, come after its question.
        let mut said = ask(&[(CAST, 12)]);
        said[7] = 1;
        said.extend(b"the name of an app");
        let ours = [head(0x1234, 0, 1, 0), dns(CAST), vec![0, 12, 0, 1]].concat();
        assert_eq!(Kind::Mdns.question(&said, false, false), Some(ours.clone()));
        // Asked for all to hear, it has no number.
        assert_eq!(Kind::Mdns.question(&said, false, true).unwrap()[..2], [0, 0]);
        assert_eq!(Kind::Mdns.question(&said, false, true).unwrap()[2..], ours[2..]);
    }

    #[test]
    fn only_names_under_local_are_asked_for_and_eight_at_most() {
        let some = ask(&[("example.com", 1), ("Kim's TV._airplay._tcp.local", 33), ("local", 1), (CAST, 6), ("a\nb.local", 1), ("tv.LOCAL", 28)]);
        let ours = Kind::Mdns.question(&some, false, false).unwrap();
        assert_eq!(ours, [head(0x1234, 0, 2, 0), dns("Kim's TV._airplay._tcp.local"), vec![0, 33, 0, 1], dns("tv.LOCAL"), vec![0, 28, 0, 1]].concat());
        assert_eq!(Kind::Mdns.question(&ask(&[("example.com", 1)]), false, false), None);
        assert_eq!(Kind::Mdns.question(&ask(&[(CAST, 12); 30]), false, false).unwrap()[5], 8);
    }

    #[test]
    fn a_pointer_in_a_name_leads_back_or_the_question_is_dropped() {
        // The second name is "_ipp" and then what follows the first part of
        // the first, at 12 + 12.
        let mut said = ask(&[(CAST, 12)]);
        said[5] = 2;
        said.extend([&[4][..], b"_ipp", &[0xc0, 24, 0, 12, 0, 1]].concat());
        let ours = Kind::Mdns.question(&said, false, false).unwrap();
        assert!(ours.ends_with(&[dns("_ipp._tcp.local"), vec![0, 12, 0, 1]].concat()));
        // To itself, forward, and in a ring.
        for (at, to) in [(12, [0xc0, 12, 0, 0]), (12, [0xc0, 14, 0xc0, 12]), (12, [1, b'a', 0xc0, 12])] {
            let mut said = head(0, 0, 1, 0);
            said.extend([&to[..], &[0; 8]].concat());
            assert_eq!(name(&said, at), None);
        }
    }

    #[test]
    fn an_answer_of_an_app_is_no_question() {
        let mut answer = ask(&[(CAST, 12)]);
        answer[2] = 0x84;
        assert_eq!(Kind::Mdns.question(&answer, false, true), None);
        assert_eq!(Kind::Ssdp.question(b"NOTIFY * HTTP/1.1\r\nNT: upnp:rootdevice\r\n\r\n", false, true), None);
        assert_eq!(Kind::Wsd.question(probe(0, "Matches", NUMBER).as_bytes(), false, false), None);
    }

    #[test]
    fn of_an_ssdp_search_only_its_word_is_kept() {
        let said = b"M-SEARCH * HTTP/1.1\r\nHost: 239.255.255.250:1900\r\nMX: 100\r\nst:  roku:ecp \r\nUSER-AGENT: an app\r\n\r\n";
        let ours = |host| format!("M-SEARCH * HTTP/1.1\r\nHOST: {host}:1900\r\nMAN: \"ssdp:discover\"\r\nMX: 2\r\nST: roku:ecp\r\n\r\n").into_bytes();
        assert_eq!(Kind::Ssdp.question(said, false, false), Some(ours("239.255.255.250")));
        assert_eq!(Kind::Ssdp.question(said, true, false), Some(ours("[FF02::C]")));
        for word in ["", "a b", "a\rX: b", "<a>", &"a".repeat(129)] {
            assert_eq!(Kind::Ssdp.question(format!("M-SEARCH * HTTP/1.1\r\nST: {word}\r\n\r\n").as_bytes(), false, false), None, "{word:?}");
        }
    }

    const NUMBER: &str = "urn:uuid:0a6dc791-2be6-4991-9af1-454778a1917a";

    fn probe(version: usize, more: &str, number: &str) -> String {
        let [d, a, _] = VERSIONS[version];
        format!(
            "<e:Envelope xmlns:w=\"{a}\"><w:Action>{d}/Probe{more}</w:Action><w:MessageID x=\"1\"> {number} </w:MessageID>\
             <d:Probe><d:Types>an:App</d:Types></d:Probe></e:Envelope>"
        )
    }

    #[test]
    fn of_a_probe_only_its_version_and_number_are_kept() {
        for version in [0, 1] {
            let ours = String::from_utf8(Kind::Wsd.question(probe(version, "", NUMBER).as_bytes(), false, false).unwrap()).unwrap();
            assert!(ours.contains(&format!("<a:MessageID>{NUMBER}</a:MessageID>")) && !ours.contains("App"), "{ours}");
            assert!(VERSIONS[version].iter().all(|v| ours.contains(v)) && !ours.contains(VERSIONS[1 - version][0]), "{ours}");
        }
        for number in ["", "an app", "uuid:0a6dc791", "uuid:0a6dc791-2be6-4991-9af1-454778a1917\"", "0a6dc791-2be6-4991-9af1-454778a1917a"] {
            assert_eq!(Kind::Wsd.question(probe(0, "", number).as_bytes(), false, false), None, "{number:?}");
        }
    }

    #[test]
    fn an_answer_is_of_its_kind_and_for_who_it_came_to() {
        let mdns = [head(0, 0x8400, 0, 1), vec![0; 9]].concat();
        let wsd = |w: &str| format!("\u{feff}<?xml?><a:Action x='1'> {}/{w}\n</a:Action><b>{0}/Probe {0}/Hello</b>", VERSIONS[0][0]).into_bytes();
        // What it is, and whether each kind takes it from one device, from all.
        for (said, takes) in [
            (mdns, [[true, true], [false, false], [false, false]]),
            (b"HTTP/1.1 200 OK\r\nST: a\r\n\r\n".to_vec(), [[false, false], [true, false], [false, false]]),
            (b"NOTIFY * HTTP/1.1\r\nNT: a\r\n\r\n".to_vec(), [[false, false], [false, true], [false, false]]),
            (wsd("ProbeMatches"), [[false, false], [false, false], [true, false]]),
            (wsd("Hello"), [[false, false], [false, false], [false, true]]),
            (wsd("Bye"), [[false, false], [false, false], [false, true]]),
            (ask(&[(CAST, 12)]), [[false, false]; 3]),
            (Vec::new(), [[false, false]; 3]),
        ] {
            let by = |port: u16| [Kind::Mdns, Kind::Ssdp, Kind::Wsd].map(|k| [false, true].map(|to_all| k.answers(&said, port, to_all)));
            assert_eq!(by(5353), takes, "{:?}", String::from_utf8_lossy(&said));
            // From another port, all the same but for mDNS.
            assert_eq!(by(40000), [[false, false], takes[1], takes[2]], "{:?}", String::from_utf8_lossy(&said));
        }
    }

    /// Cut anywhere and with any one byte changed: no panic, and what is
    /// written is a question by the same rules. Nothing is also an answer.
    #[test]
    fn broken_questions_are_dropped_or_written_whole_and_none_is_an_answer() {
        let ssdp = b"M-SEARCH * HTTP/1.1\r\nST: ssdp:all\r\n\r\n".to_vec();
        let mut mdns = ask(&[(CAST, 12), ("tv.local", 1)]);
        mdns[5] = 3;
        mdns.extend([0xc0, 24, 0, 12, 0, 1]);
        // What says one thing and has the words of another in it, too.
        let mixed = |a: &str, b: &str| probe(0, a, NUMBER).replace("an:App", &format!("<Action>{}/{b}</Action>", VERSIONS[1][0])).into_bytes();
        for (kind, said) in [
            (Kind::Mdns, mdns),
            (Kind::Ssdp, ssdp),
            (Kind::Ssdp, b"NOTIFY * HTTP/1.1\r\nM-SEARCH * HTTP/1.1\r\nST: ssdp:all\r\n\r\n".to_vec()),
            (Kind::Wsd, probe(1, "", NUMBER).into_bytes()),
            (Kind::Wsd, mixed("", "Hello")),
            (Kind::Wsd, mixed("Matches", "Probe")),
        ] {
            let mut tried: Vec<Vec<u8>> = (0..said.len()).map(|n| said[..n].to_vec()).collect();
            for at in 0..said.len() {
                for byte in [0, 1, 63, 64, 192, 193, 255, b'<', b'\n'] {
                    let mut other = said.clone();
                    other[at] = byte;
                    tried.push(other);
                }
            }
            for t in tried {
                let answers = [false, true].map(|to_all| kind.answers(&t, kind.port(), to_all));
                if let Some(ours) = kind.question(&t, false, false) {
                    assert_eq!(answers, [false, false], "{:?}", String::from_utf8_lossy(&t));
                    assert_eq!(kind.question(&ours, false, false), Some(ours));
                }
            }
        }
    }
}
