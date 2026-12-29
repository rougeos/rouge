// SPDX-License-Identifier: GPL-3.0-only
//! Whether the internet is there: asked of rouge-online (os/services/online),
//! which has a network, no rights and no secrets, and is gone with its answer.
//! It has read what a stranger sent, so it may say four words, and with one of
//! them an address in numbers, and nothing else.

use std::net::IpAddr;
use std::path::Path;
use std::time::Duration;

use tokio::net::UnixStream;

use crate::messages::Internet;

pub const SOCKET: &str = "/run/rouge-online/socket";
/// It gives up after 5 s, or half a second more: the kernel's long timers are
/// that coarse. The rest is for its start.
const TIME: Duration = Duration::from_millis(if cfg!(test) { 1000 } else { 7000 });
/// Longer than any line of its, to see that there is no more.
const LINE_MAX: usize = 64;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Found {
    pub internet: Internet,
    /// With sign_in: the page to open, where it is not nobody's.
    pub open: Option<String>,
}

fn parse(line: &[u8]) -> Option<Found> {
    let line = std::str::from_utf8(line).ok()?.strip_suffix('\n')?;
    let (word, whom) = line.split_once(' ').map_or((line, None), |(word, whom)| (word, Some(whom)));
    let (internet, open) = match (word, whom) {
        ("online", None) => (Internet::Online, None),
        ("no_internet", None) => (Internet::NoInternet, None),
        ("unknown", None) => (Internet::Unknown, None),
        ("sign_in", None) => (Internet::SignIn, None),
        // The text is ours, made of the number.
        ("sign_in", Some(whom)) => match whom.parse().ok()? {
            IpAddr::V4(ip) => (Internet::SignIn, Some(format!("http://{ip}/"))),
            IpAddr::V6(ip) => (Internet::SignIn, Some(format!("http://[{ip}]/"))),
        },
        _ => return None,
    };
    Some(Found { internet, open })
}

/// What a program of rouge-online writes before it closes. None: not in
/// `time`, or more than `LINE` bytes less one.
pub(crate) async fn line<const LINE: usize>(socket: &Path, time: Duration) -> Option<Vec<u8>> {
    let line = async {
        let stream = UnixStream::connect(socket).await.ok()?;
        let (mut line, mut read) = ([0; LINE], 0);
        while read < line.len() {
            stream.readable().await.ok()?;
            match stream.try_read(&mut line[read..]) {
                Ok(0) => return Some(line[..read].to_vec()),
                Ok(n) => read += n,
                Err(e) if e.kind() == std::io::ErrorKind::WouldBlock => {}
                Err(_) => return None,
            }
        }
        None
    };
    tokio::time::timeout(time, line).await.ok().flatten()
}

/// None: no answer in time, or none that it may give.
pub async fn ask(socket: &Path) -> Option<Found> {
    parse(&line::<LINE_MAX>(socket, TIME).await?)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn each_line_that_it_may_say() {
        let found = |internet, open: Option<&str>| Some(Found { internet, open: open.map(String::from) });
        for (line, expected) in [
            ("online\n", found(Internet::Online, None)),
            ("no_internet\n", found(Internet::NoInternet, None)),
            ("unknown\n", found(Internet::Unknown, None)),
            ("sign_in\n", found(Internet::SignIn, None)),
            ("sign_in 203.0.113.7\n", found(Internet::SignIn, Some("http://203.0.113.7/"))),
            ("sign_in 2001:db8::7\n", found(Internet::SignIn, Some("http://[2001:db8::7]/"))),
        ] {
            assert_eq!(parse(line.as_bytes()), expected, "{line}");
        }
        for line in [
            "", "\n", "online", "Online\n", "online\n\n", "online\nonline\n", "offline\n", "online 203.0.113.7\n", "unknown 203.0.113.7\n", "sign_in \n",
            "sign_in  203.0.113.7\n", "sign_in 203.0.113.7 \n", "sign_in 203.0.113.7:81\n", "sign_in 203.0.113.7/x\n", "sign_in [2001:db8::7]\n",
            "sign_in fe80::1%eth0\n", "sign_in portal.example\n", "sign_in http://203.0.113.7/\n", "sign_in 203.0.113.7\r\n",
        ] {
            assert_eq!(parse(line.as_bytes()), None, "{line:?}");
        }
        assert_eq!(parse(b"sign_in \xff\n"), None);
    }
}
