//! Where a secret goes: the descriptor an app gave. A pipe or a Unix stream socket, written
//! without waiting; anything else is refused before a byte is written. The flags of the app's own
//! open file are left as they are.

use std::os::fd::{AsRawFd, OwnedFd};

use rustix::fs::{FileType, Mode, OFlags};
use rustix::net::{AddressFamily, SendFlags, SocketType, sockopt};

#[derive(Debug)]
pub enum Sink {
    /// Our own open file of the app's pipe, which does not block.
    Pipe(OwnedFd),
    Socket(OwnedFd),
}

impl Sink {
    pub fn new(fd: OwnedFd) -> Result<Sink, &'static str> {
        const REFUSED: &str = "the descriptor is no pipe or Unix stream socket to write to";
        let stat = rustix::fs::fstat(&fd).map_err(|_| REFUSED)?;
        match FileType::from_raw_mode(stat.st_mode) {
            FileType::Fifo => {
                let access = rustix::fs::fcntl_getfl(&fd).map_err(|_| REFUSED)? & OFlags::RWMODE;
                if access == OFlags::RDONLY {
                    return Err(REFUSED);
                }
                // Opened anew, the pipe has flags of our own.
                let flags = OFlags::WRONLY | OFlags::NONBLOCK | OFlags::NOCTTY | OFlags::CLOEXEC;
                let ours = rustix::fs::open(format!("/proc/self/fd/{}", fd.as_raw_fd()), flags, Mode::empty());
                ours.map(Sink::Pipe).map_err(|_| "the pipe cannot be written to")
            }
            FileType::Socket => {
                let unix = sockopt::socket_domain(&fd) == Ok(AddressFamily::UNIX);
                let stream = sockopt::socket_type(&fd) == Ok(SocketType::STREAM);
                if unix && stream { Ok(Sink::Socket(fd)) } else { Err(REFUSED) }
            }
            _ => Err(REFUSED),
        }
    }

    /// All of BYTES at once, or a refusal. It never waits for the reader.
    pub fn write(&self, bytes: &[u8]) -> Result<(), &'static str> {
        let written = match self {
            Sink::Pipe(fd) => rustix::io::write(fd, bytes),
            Sink::Socket(fd) => rustix::net::send(fd, bytes, SendFlags::DONTWAIT | SendFlags::NOSIGNAL),
        };
        if written == Ok(bytes.len()) { Ok(()) } else { Err("the secret could not be written at once") }
    }
}

#[cfg(test)]
mod tests {
    use std::fs::File;
    use std::io::Read;
    use std::net::UdpSocket;
    use std::os::unix::net::{UnixDatagram, UnixStream};

    use super::*;

    const BYTES: [u8; 64] = [42; 64];

    fn pipe() -> (File, OwnedFd) {
        let (read, write) = rustix::pipe::pipe().unwrap();
        (File::from(read), write)
    }

    #[test]
    fn a_pipe_and_a_stream_socket_get_the_bytes() {
        let (mut read, write) = pipe();
        Sink::new(write).unwrap().write(&BYTES).unwrap();
        let mut got = Vec::new();
        read.read_to_end(&mut got).unwrap();
        assert_eq!(got, BYTES);

        let (mut ours, theirs) = UnixStream::pair().unwrap();
        Sink::new(theirs.into()).unwrap().write(&BYTES).unwrap();
        let mut got = Vec::new();
        ours.read_to_end(&mut got).unwrap();
        assert_eq!(got, BYTES);
    }

    /// Fills FD until it takes no more, and returns with its flags as they were.
    fn fill(fd: &OwnedFd) {
        let flags = rustix::fs::fcntl_getfl(fd).unwrap();
        rustix::fs::fcntl_setfl(fd, flags | OFlags::NONBLOCK).unwrap();
        while rustix::io::write(fd, &[0; 1]).is_ok() || rustix::io::write(fd, &[0; 4096]).is_ok() {}
        rustix::fs::fcntl_setfl(fd, flags).unwrap();
    }

    #[test]
    fn a_full_pipe_or_socket_is_a_refusal_at_once_and_the_callers_flags_stay() {
        let (_read, write) = pipe();
        fill(&write);
        let kept = write.try_clone().unwrap();
        assert!(Sink::new(write).unwrap().write(&BYTES).is_err());
        assert!(!rustix::fs::fcntl_getfl(&kept).unwrap().contains(OFlags::NONBLOCK));

        let (_reader, theirs) = UnixStream::pair().unwrap();
        let theirs = OwnedFd::from(theirs);
        fill(&theirs);
        let kept = theirs.try_clone().unwrap();
        assert!(Sink::new(theirs).unwrap().write(&BYTES).is_err());
        assert!(!rustix::fs::fcntl_getfl(&kept).unwrap().contains(OFlags::NONBLOCK));
    }

    #[test]
    fn a_pipe_nobody_reads_is_a_refusal() {
        let (read, write) = pipe();
        drop(read);
        // Rust's runtime ignores SIGPIPE, so this is an error and not the end of the program.
        assert!(Sink::new(write).unwrap().write(&BYTES).is_err());
    }

    #[test]
    fn anything_else_is_refused() {
        let (read, _write) = pipe();
        assert!(Sink::new(read.into()).is_err(), "the reading end");
        let file = File::options().read(true).write(true).open("/dev/null").unwrap();
        assert!(Sink::new(file.into()).is_err(), "a device");
        let path = std::env::temp_dir().join(format!("rouge-secrets-{}-sink", std::process::id()));
        assert!(Sink::new(File::create(&path).unwrap().into()).is_err(), "a file");
        std::fs::remove_file(path).unwrap();
        let (datagram, _other) = UnixDatagram::pair().unwrap();
        assert!(Sink::new(datagram.into()).is_err(), "a datagram socket");
        assert!(Sink::new(UdpSocket::bind("127.0.0.1:0").unwrap().into()).is_err(), "a network socket");
    }
}
