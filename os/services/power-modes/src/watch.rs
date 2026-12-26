//! The kernel says when a file of its own changes, to whoever waits for it
//! with `poll` (POLLPRI), after having read it. No clock is involved.

use std::fs::File;
use std::io::{Read, Seek};
use std::os::fd::AsRawFd;
use std::path::PathBuf;

use tokio::sync::mpsc::{Receiver, channel};

/// Reads every file, which the kernel wants before it says the next change,
/// and drops those that no longer read. A file whose node is gone answers
/// `poll` at once and for ever, so keeping one would spin.
fn read_all(files: &mut Vec<File>) {
    let mut text = String::new();
    files.retain_mut(|file| {
        text.clear();
        file.rewind()
            .and_then(|()| file.read_to_string(&mut text))
            .is_ok()
    });
}

/// A message for each change of any of the files that are there. A thread of
/// its own waits, and ends when no file is left, which closes the channel. An
/// ordinary file, as the tests use, never changes for it.
pub fn files(paths: Vec<PathBuf>) -> Receiver<()> {
    let (send, receive) = channel(1);
    let mut files: Vec<File> = paths.iter().filter_map(|p| File::open(p).ok()).collect();
    std::thread::spawn(move || {
        loop {
            read_all(&mut files);
            if files.is_empty() {
                break;
            }
            let mut polled: Vec<libc::pollfd> = files
                .iter()
                .map(|f| libc::pollfd {
                    fd: f.as_raw_fd(),
                    events: libc::POLLPRI,
                    revents: 0,
                })
                .collect();
            // SAFETY: `polled` is an array of that many pollfd, alive for the
            // call, and its descriptors belong to `files`, which live on.
            let n = unsafe { libc::poll(polled.as_mut_ptr(), polled.len() as libc::nfds_t, -1) };
            if n < 0 {
                if std::io::Error::last_os_error().kind() == std::io::ErrorKind::Interrupted {
                    continue;
                }
                break;
            }
            // Full means a message is waiting already, which is enough.
            if send.try_send(()).is_err() && send.is_closed() {
                break;
            }
        }
    });
    receive
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_file_that_cannot_be_read_is_dropped() {
        // A folder opens and then refuses every read.
        let good = File::open(concat!(env!("CARGO_MANIFEST_DIR"), "/Cargo.toml")).unwrap();
        let gone = File::open(env!("CARGO_MANIFEST_DIR")).unwrap();
        let mut files = vec![gone, good];
        read_all(&mut files);
        assert_eq!(files.len(), 1);
        assert!(files[0].metadata().unwrap().is_file());
    }

    #[test]
    fn with_no_file_left_the_channel_closes() {
        let mut changes = files(vec![env!("CARGO_MANIFEST_DIR").into()]);
        assert_eq!(changes.blocking_recv(), None);
    }
}
