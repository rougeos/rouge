// SPDX-License-Identifier: GPL-3.0-only
//! The file that names our servers. This program alone reads it:
//!
//! ```text
//! # A line of words.
//! name online.example
//! address 203.0.113.7
//! address 2001:db8::7
//! until 2028-06-30
//! -----BEGIN CERTIFICATE-----
//! ```
//!
//! One name, up to two addresses, and the roots that the servers' certificates
//! come from: those and no others. With no address the name is looked up. `until`
//! is the last day on which the addresses, or else the name, are surely ours.
//! After it they may be anybody's, so the file counts as absent, and a computer
//! that was not updated asks nobody's address again.

use std::fs;
use std::io::{ErrorKind, Write};
use std::net::IpAddr;
use std::path::{Path, PathBuf};
use std::time::{Duration, SystemTime};

const DAY: u64 = 24 * 60 * 60;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Server {
    pub name: String,
    pub addresses: Vec<IpAddr>,
    /// In days since 1970.
    pub until: u64,
    /// Where the roots are: this file.
    pub path: PathBuf,
}

impl Server {
    /// None: there is none, it is not whole, or its last day is over.
    pub fn read(path: &Path) -> Option<Server> {
        let text = match fs::read_to_string(path) {
            Err(e) if e.kind() == ErrorKind::NotFound => return None,
            text => text.ok(),
        };
        let server = text.and_then(|text| Server::parse(&text, path));
        if server.is_none() {
            let _ = writeln!(std::io::stderr(), "rouge-online: the file that names the servers is not whole; it is not used");
        }
        let today = SystemTime::now().duration_since(SystemTime::UNIX_EPOCH).unwrap_or(Duration::ZERO).as_secs() / DAY;
        server.filter(|s| today <= s.until)
    }

    /// The roots are OpenSSL's to read, at each question. If they are damaged, no
    /// certificate is right. The build looks at them (tests/server.rs).
    pub fn parse(text: &str, path: &Path) -> Option<Server> {
        let (head, _roots) = text.split_once("\n-----BEGIN CERTIFICATE-----\n")?;
        let (mut name, mut until, mut addresses) = (None, None, Vec::new());
        for line in head.lines().filter(|l| !l.is_empty() && !l.starts_with('#')) {
            match line.split_once(' ')? {
                ("name", word) if name.is_none() && is_name(word) => name = Some(word.to_string()),
                ("until", word) if until.is_none() => until = Some(day(word)?),
                ("address", word) if addresses.len() < 2 => addresses.push(word.parse().ok()?),
                _ => return None,
            }
        }
        let server = Server { name: name?, addresses, until: until?, path: path.into() };
        (server.addresses.is_empty() || server.addresses.first() != server.addresses.get(1)).then_some(server)
    }
}

fn is_name(word: &str) -> bool {
    // No dot at an end, nor two together.
    !word.split('.').any(str::is_empty) && word.bytes().all(|b| matches!(b, b'a'..=b'z' | b'0'..=b'9' | b'-' | b'.'))
}

/// Days since 1970 of a day such as 2028-06-30.
fn day(word: &str) -> Option<u64> {
    let mut parts = word.split('-').map(|p| p.parse::<u64>().ok());
    let (Some(Some(y)), Some(Some(m)), Some(Some(d)), None) = (parts.next(), parts.next(), parts.next(), parts.next()) else { return None };
    if !(1971..=9999).contains(&y) || !(1..=12).contains(&m) || !(1..=31).contains(&d) {
        return None;
    }
    // Years that begin in March have their odd day at the end.
    let (y, m) = if m > 2 { (y, m - 3) } else { (y - 1, m + 9) };
    Some(365 * y + y / 4 - y / 100 + y / 400 + (153 * m + 2) / 5 + d - 1 - 719_468)
}
