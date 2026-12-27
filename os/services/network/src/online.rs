// SPDX-License-Identifier: MIT
//! Whether the network wants a sign-in page first: asked of rouge-online
//! (os/services/online), which has a network, no rights and no secrets, and is
//! gone with its answer. It has read what a stranger sent, so it may say two
//! words and nothing else.

use std::path::Path;
use std::time::Duration;

use tokio::net::UnixStream;

use crate::messages::Internet;

pub const SOCKET: &str = "/run/rouge-online/socket";
/// It gives up after 5 s, or half a second more: the kernel's long timers are
/// that coarse. The rest is for its start.
const TIME: Duration = Duration::from_millis(if cfg!(test) { 1000 } else { 7000 });
const WORDS: [(&[u8], Internet); 2] = [(b"sign_in\n", Internet::SignIn), (b"unknown\n", Internet::Unknown)];

/// None: no answer in time, or none that it may give.
pub async fn ask(socket: &Path) -> Option<Internet> {
    let line = async {
        let stream = UnixStream::connect(socket).await.ok()?;
        // Longer than any word, to see that there is no more.
        let (mut line, mut read) = ([0; 16], 0);
        while read < line.len() {
            stream.readable().await.ok()?;
            match stream.try_read(&mut line[read..]) {
                Ok(0) => return WORDS.iter().find(|(word, _)| *word == &line[..read]).map(|(_, internet)| *internet),
                Ok(n) => read += n,
                Err(e) if e.kind() == std::io::ErrorKind::WouldBlock => {}
                Err(_) => return None,
            }
        }
        None
    };
    tokio::time::timeout(TIME, line).await.ok().flatten()
}
