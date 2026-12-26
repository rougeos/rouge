//! The kernel says when a file of its own changes, to whoever waits for it
//! with `poll` (POLLPRI), after having read it. No clock is involved.

use std::fs::File;
use std::io::{Read, Seek};
use std::os::fd::AsRawFd;
use std::path::PathBuf;

use tokio::sync::mpsc::{Receiver, channel};

/// A message for each change of any of the files that are there. A thread of
/// its own waits; an ordinary file, as the tests use, never changes for it.
pub fn files(paths: Vec<PathBuf>) -> Receiver<()> {
    let (send, receive) = channel(1);
    let mut files: Vec<File> = paths.iter().filter_map(|p| File::open(p).ok()).collect();
    std::thread::spawn(move || {
        let mut polled: Vec<libc::pollfd> = files
            .iter()
            .map(|f| libc::pollfd {
                fd: f.as_raw_fd(),
                events: libc::POLLPRI,
                revents: 0,
            })
            .collect();
        loop {
            let mut text = String::new();
            for file in &mut files {
                text.clear();
                // A file that cannot be read any more says nothing new.
                let _ = file.rewind().and_then(|()| file.read_to_string(&mut text));
            }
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
