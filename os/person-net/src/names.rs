//! Names inside the person's network. The sockets listen inside it; the
//! questions go on to the computer's resolver, from the computer's network,
//! byte for byte. Nothing of a question is read.
//!
//! Part of the holder's loop: nothing here waits. When the places are full, the
//! question that has waited longest gives way, so that no number of slow ones
//! keeps a new one out.

use crate::sys::{self, Res};
use std::io::{self, Read, Write};
use std::net::{Ipv4Addr, Shutdown, SocketAddr, SocketAddrV4, TcpListener, TcpStream, UdpSocket};
use std::os::fd::{AsRawFd, RawFd};
use std::time::{Duration, Instant};

/// Where apps ask: the address their resolv.conf names.
pub const HERE: &str = "127.0.0.53:53";
/// The computer's resolver, where a program outside asks it too, so that names
/// it knows by itself (the hosts file, this computer's own, `.local`) are the
/// same inside. Its second address, 127.0.0.54, only passes questions on.
pub const THERE: SocketAddrV4 = SocketAddrV4::new(Ipv4Addr::new(127, 0, 0, 53), 53);

const UDP_PLACES: usize = 256;
const TCP_PLACES: usize = 32;
/// How long one UDP question waits for its answer.
const UDP_WAIT: Duration = Duration::from_secs(5);
/// How long one TCP connection has for all of it.
const TCP_WAIT: Duration = Duration::from_secs(10);

struct Question {
    to_resolver: UdpSocket,
    asker: SocketAddr,
    until: Instant,
}

/// One direction of a TCP connection: what was read and is not written yet.
#[derive(Default)]
struct Half {
    held: Vec<u8>,
    ended: bool,
}

impl Half {
    /// Moves what can be moved without waiting.
    fn pass(&mut self, from: &mut TcpStream, to: &mut TcpStream) -> io::Result<()> {
        if self.held.is_empty() && !self.ended {
            let mut buffer = [0; 4096];
            match from.read(&mut buffer) {
                Ok(0) => {
                    self.ended = true;
                    let _ = to.shutdown(Shutdown::Write);
                }
                Ok(n) => self.held.extend_from_slice(&buffer[..n]),
                Err(e) if e.kind() == io::ErrorKind::WouldBlock => {}
                Err(e) => return Err(e),
            }
        }
        if !self.held.is_empty() {
            match to.write(&self.held) {
                Ok(n) => drop(self.held.drain(..n)),
                Err(e) if e.kind() == io::ErrorKind::WouldBlock => {}
                Err(e) => return Err(e),
            }
        }
        Ok(())
    }

    /// What to wait for: to read, when nothing is held, else to write.
    fn wants(&self) -> (libc::c_short, libc::c_short) {
        if !self.held.is_empty() {
            (0, libc::POLLOUT)
        } else if !self.ended {
            (libc::POLLIN, 0)
        } else {
            (0, 0)
        }
    }
}

struct Connection {
    asker: TcpStream,
    resolver: TcpStream,
    up: Half,
    down: Half,
    until: Instant,
}

fn question(bytes: &[u8], asker: SocketAddr, to: SocketAddrV4) -> io::Result<Question> {
    let to_resolver = UdpSocket::bind("127.0.0.1:0")?;
    to_resolver.connect(to)?;
    to_resolver.set_nonblocking(true)?;
    to_resolver.send(bytes)?;
    Ok(Question { to_resolver, asker, until: Instant::now() + UDP_WAIT })
}

/// The way to the resolver may still be opening: until it is, reading and
/// writing there say "not yet".
fn connection(asker: TcpStream, to: SocketAddrV4) -> io::Result<Connection> {
    asker.set_nonblocking(true)?;
    let resolver = sys::connect_tcp(to)?;
    Ok(Connection { asker, resolver, up: Half::default(), down: Half::default(), until: Instant::now() + TCP_WAIT })
}

/// Adds one that has its socket; when all places are taken, the oldest goes.
fn place<T>(places: &mut Vec<T>, most: usize, new: io::Result<T>) {
    if let Ok(new) = new {
        if places.len() == most {
            places.remove(0);
        }
        places.push(new);
    }
}

pub struct Names {
    udp: UdpSocket,
    tcp: TcpListener,
    to: SocketAddrV4,
    /// Both oldest first.
    questions: Vec<Question>,
    connections: Vec<Connection>,
}

impl Names {
    pub fn new(udp: UdpSocket, tcp: TcpListener, to: SocketAddrV4) -> Res<Names> {
        udp.set_nonblocking(true).and(tcp.set_nonblocking(true)).map_err(|e| format!("names: {e}"))?;
        Ok(Names { udp, tcp, to, questions: Vec::new(), connections: Vec::new() })
    }

    /// Adds what is waited for, and says for how many milliseconds at most.
    pub fn watch(&self, watched: &mut Vec<(RawFd, libc::c_short)>) -> i32 {
        watched.extend([(self.udp.as_raw_fd(), libc::POLLIN), (self.tcp.as_raw_fd(), libc::POLLIN)]);
        watched.extend(self.questions.iter().map(|q| (q.to_resolver.as_raw_fd(), libc::POLLIN)));
        for c in &self.connections {
            let (up_in, up_out) = c.up.wants();
            let (down_in, down_out) = c.down.wants();
            for (file, events) in [(&c.asker, up_in | down_out), (&c.resolver, down_in | up_out)] {
                // A file that nothing is waited for is left out, so that one
                // whose other end is gone does not turn the loop.
                watched.push((if events == 0 { -1 } else { file.as_raw_fd() }, events));
            }
        }
        let next = self.questions.iter().map(|q| q.until).chain(self.connections.iter().map(|c| c.until)).min();
        next.map_or(-1, |t| t.saturating_duration_since(Instant::now()).as_millis() as i32 + 1)
    }

    /// Does what can be done, by what `watch` had added.
    pub fn turn(&mut self, got: &[libc::c_short]) {
        let Names { udp, tcp, to, questions, connections } = self;
        let now = Instant::now();
        let mut buffer = [0; 65535];
        let mut at = 2;
        questions.retain(|q| {
            let ready = got[at] != 0;
            at += 1;
            if ready {
                if let Ok(n) = q.to_resolver.recv(&mut buffer) {
                    let _ = udp.send_to(&buffer[..n], q.asker);
                }
            }
            !ready && q.until > now
        });
        connections.retain_mut(|c| {
            let ready = got[at] != 0 || got[at + 1] != 0;
            at += 2;
            let Connection { asker, resolver, up, down, until } = c;
            let broken = ready && (up.pass(asker, resolver).is_err() || down.pass(resolver, asker).is_err());
            !broken && *until > now && !(down.ended && down.held.is_empty())
        });

        if got[0] != 0 {
            // As many as there are places for, then the others' turn.
            for _ in 0..UDP_PLACES {
                let Ok((n, asker)) = udp.recv_from(&mut buffer) else { break };
                place(questions, UDP_PLACES, question(&buffer[..n], asker, *to));
            }
        }
        if got[1] != 0 {
            if let Some((asker, _)) = sys::accepted(tcp.accept()) {
                place(connections, TCP_PLACES, connection(asker, *to));
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::atomic::{AtomicUsize, Ordering};
    use std::sync::Arc;

    /// A resolver that never answers what starts with `s`, but counts it, and
    /// answers the rest with what was asked. A `stuck` one neither takes a
    /// connection nor refuses it: its queue is full.
    fn resolver(stuck: bool) -> (SocketAddrV4, Arc<AtomicUsize>) {
        let udp = UdpSocket::bind("127.0.0.1:0").unwrap();
        let SocketAddr::V4(at) = udp.local_addr().unwrap() else { unreachable!() };
        let tcp = TcpListener::bind(at).unwrap();
        let slow = Arc::new(AtomicUsize::new(0));
        let seen = slow.clone();
        std::thread::spawn(move || {
            let mut b = [0; 512];
            while let Ok((n, from)) = udp.recv_from(&mut b) {
                if b[0] == b's' {
                    seen.fetch_add(1, Ordering::SeqCst);
                } else {
                    udp.send_to(&b[..n], from).unwrap();
                }
            }
        });
        if stuck {
            unsafe { libc::listen(tcp.as_raw_fd(), 0) };
            std::mem::forget([(); 4].map(|_| sys::connect_tcp(at)));
            std::thread::sleep(Duration::from_millis(200));
            assert!(TcpStream::connect_timeout(&at.into(), Duration::from_millis(300)).is_err());
            std::mem::forget(tcp);
            return (at, slow);
        }
        std::thread::spawn(move || {
            for s in tcp.incoming() {
                let s = s.unwrap();
                std::thread::spawn(move || io::copy(&mut &s, &mut &s));
            }
        });
        (at, slow)
    }

    /// Names in a loop of their own; where they are asked.
    fn names(to: SocketAddrV4) -> SocketAddr {
        let udp = UdpSocket::bind("127.0.0.1:0").unwrap();
        let at = udp.local_addr().unwrap();
        let mut names = Names::new(udp, TcpListener::bind(at).unwrap(), to).unwrap();
        std::thread::spawn(move || loop {
            let mut watched = Vec::new();
            let wait = names.watch(&mut watched);
            names.turn(&sys::poll(&watched, wait).unwrap());
        });
        at
    }

    /// How long a question over UDP takes that is answered at once.
    fn quick(at: SocketAddr) -> Duration {
        let ask = UdpSocket::bind("127.0.0.1:0").unwrap();
        ask.set_read_timeout(Some(Duration::from_secs(3))).unwrap();
        let began = Instant::now();
        ask.send_to(b"quick", at).unwrap();
        let mut b = [0; 512];
        let n = ask.recv(&mut b).unwrap();
        assert_eq!(&b[..n], b"quick");
        began.elapsed()
    }

    #[test]
    fn with_every_place_taken_a_new_question_is_answered() {
        let (to, slow) = resolver(false);
        let at = names(to);
        let ask = UdpSocket::bind("127.0.0.1:0").unwrap();
        // One after the other, each seen by the resolver: so all have a place.
        for n in 1..=UDP_PLACES + 10 {
            ask.send_to(b"slow", at).unwrap();
            while slow.load(Ordering::SeqCst) < n {
                std::thread::yield_now();
            }
        }
        quick(at);
    }

    #[test]
    fn a_connection_lives_until_its_time_is_over_and_no_longer() {
        let mut s = TcpStream::connect(names(resolver(false).0)).unwrap();
        s.set_read_timeout(Some(TCP_WAIT + Duration::from_secs(5))).unwrap();
        let began = Instant::now();
        let mut last = began.elapsed();
        while s.write_all(b"x").is_ok() && s.read_exact(&mut [0]).is_ok() {
            last = began.elapsed();
            std::thread::sleep(Duration::from_millis(200));
        }
        assert!(last >= TCP_WAIT - Duration::from_secs(1), "answered until {last:?}");
        assert!(began.elapsed() <= TCP_WAIT + Duration::from_secs(2));
    }

    #[test]
    fn a_resolver_that_takes_no_connection_holds_up_no_other_name() {
        let at = names(resolver(true).0);
        let askers = [(); 5].map(|_| TcpStream::connect(at).unwrap());
        // And some that are gone again before they are taken.
        for _ in 0..5 {
            drop(TcpStream::connect(at).unwrap());
        }
        for _ in 0..10 {
            assert!(quick(at) < Duration::from_millis(100));
        }
        drop(askers);
    }
}
