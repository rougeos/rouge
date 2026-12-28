//! One connection of the certificate socket: waits for the client's first
//! byte, then becomes `p11-kit remote` over the computer's trust store, read
//! only, on the connection it was given as its input and output. A connection
//! that says nothing is closed: it holds one of a bounded number.

use std::os::unix::process::CommandExt;
use std::process::Command;

/// A client sends its first byte as it connects.
const FIRST_WORD_MS: i32 = 10_000;

/// True if there is something to read, or the other end has closed, within `limit`.
fn spoke(fd: i32, limit_ms: i32) -> bool {
    let mut poll = libc::pollfd {
        fd,
        events: libc::POLLIN,
        revents: 0,
    };
    // SAFETY: one pollfd, as the count says.
    unsafe { libc::poll(&mut poll, 1, limit_ms) == 1 }
}

fn main() {
    if !spoke(0, FIRST_WORD_MS) {
        return;
    }
    // The byte is still there: poll read nothing.
    let error = Command::new("/usr/bin/p11-kit")
        .args([
            "remote",
            "--provider",
            "p11-kit-trust.so",
            "pkcs11:model=p11-kit-trust?write-protected=yes",
        ])
        .exec();
    rouge_peer::log!("p11-kit: {error}");
    std::process::exit(1);
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Write;
    use std::os::fd::AsRawFd;
    use std::os::unix::net::UnixStream;

    #[test]
    fn silence_is_not_waited_for() {
        let (mut client, server) = UnixStream::pair().unwrap();
        assert!(!spoke(server.as_raw_fd(), 50));
        client.write_all(&[0]).unwrap();
        assert!(spoke(server.as_raw_fd(), 50));
    }
}
