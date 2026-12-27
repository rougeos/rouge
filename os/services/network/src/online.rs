// SPDX-License-Identifier: MIT
//! Whether the network wants a sign-in page first: asked of rouge-online
//! (os/services/online), which has a network, no rights and no secrets, and is
//! gone with its answer. It has read what strangers sent, so its line is held
//! to the interface's limits here once more.

use std::path::Path;
use std::time::Duration;

use tokio::net::UnixStream;

use crate::messages::Internet;

pub const SOCKET: &str = "/run/rouge-online/socket";
/// It gives up after 5 s, or half a second more: the kernel's long timers are
/// that coarse. The rest is for its start.
const TIME: Duration = Duration::from_millis(if cfg!(test) { 1000 } else { 7000 });
const PAGE_MAX: usize = 2048;
const LINE_MAX: usize = "sign_in \n".len() + PAGE_MAX;

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Found {
    /// Nobody answered, or nothing that says more.
    Unknown,
    /// The page's address, if it is one that can be used.
    SignIn(Option<String>),
}

impl Found {
    pub fn internet(&self) -> Internet {
        match self {
            Found::Unknown => Internet::Unknown,
            Found::SignIn(_) => Internet::SignIn,
        }
    }

    pub fn page(&self) -> Option<&String> {
        if let Found::SignIn(page) = self { page.as_ref() } else { None }
    }
}

/// None: no answer in time, or none that it may give.
pub async fn ask(socket: &Path) -> Option<Found> {
    let line = async {
        let stream = UnixStream::connect(socket).await.ok()?;
        // One byte more, to see that there is no more.
        let (mut line, mut read) = ([0; LINE_MAX + 1], 0);
        while read < line.len() {
            stream.readable().await.ok()?;
            match stream.try_read(&mut line[read..]) {
                Ok(0) => return found(&line[..read]),
                Ok(n) => read += n,
                Err(e) if e.kind() == std::io::ErrorKind::WouldBlock => {}
                Err(_) => return None,
            }
        }
        None
    };
    tokio::time::timeout(TIME, line).await.ok().flatten()
}

fn found(line: &[u8]) -> Option<Found> {
    match std::str::from_utf8(line).ok()?.strip_suffix('\n')? {
        "unknown" => Some(Found::Unknown),
        "sign_in" => Some(Found::SignIn(None)),
        line => line.strip_prefix("sign_in ").filter(|page| is_page(page)).map(|page| Found::SignIn(Some(page.into()))),
    }
}

/// The interface's limits of `sign_in_page`.
fn is_page(page: &str) -> bool {
    let is_plain = |b: u8| b.is_ascii_graphic() && !b"\"<>\\^`{|}".contains(&b);
    page.len() <= PAGE_MAX && (page.starts_with("http://") || page.starts_with("https://")) && page.bytes().all(is_plain)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_what_it_may_say() {
        let page = |page: &str| Some(Found::SignIn(Some(page.into())));
        assert_eq!(found(b"unknown\n"), Some(Found::Unknown));
        assert_eq!(found(b"sign_in\n"), Some(Found::SignIn(None)));
        assert_eq!(found(b"sign_in http://a.example/x?y=z\n"), page("http://a.example/x?y=z"));
        let long = format!("https://a.example/{}", "x".repeat(PAGE_MAX - "https://a.example/".len()));
        assert_eq!(found(format!("sign_in {long}\n").as_bytes()), page(&long));
        for line in [
            "", "\n", "unknown", "online\n", "Unknown\n", "unknown\n\n", "sign_in \n", "sign_in ftp://a.example/\n", "sign_in http://a b\n",
            "sign_in http://a.example/\u{1b}[2J\n", "sign_in http://a.example/\"\n", "sign_in http://a.example/é\n", "sign_in http://a\nunknown\n",
            &format!("sign_in {long}x\n"),
        ] {
            assert_eq!(found(line.as_bytes()), None, "{line:?}");
        }
        assert_eq!(found(b"sign_in http://\xff\n"), None);
    }
}
