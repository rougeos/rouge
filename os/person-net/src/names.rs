//! Names inside the person's network. The sockets listen inside it; the
//! questions go on to the computer's resolver, from the computer's network,
//! byte for byte. Nothing of a question is read.
//!
//! One loop. When the places are full, the question that has waited longest
//! gives way, so that no number of slow ones keeps a new one out.

use crate::sys::{self, Res};
use std::io::{self, Read, Write};
use std::net::{Shutdown, SocketAddr, TcpListener, TcpStream, UdpSocket};
use std::os::fd::AsRawFd;
use std::time::{Duration, Instant};

/// Where apps ask: the address their resolv.conf names.
pub const HERE: &str = "127.0.0.53:53";
/// The computer's resolver, where a program outside asks it too, so that names
/// it knows by itself (the hosts file, this computer's own, `.local`) are the
/// same inside. Its second address, 127.0.0.54, only passes questions on.
const THERE: &str = "127.0.0.53:53";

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

fn question(bytes: &[u8], asker: SocketAddr, to: SocketAddr) -> io::Result<Question> {
    let to_resolver = UdpSocket::bind("127.0.0.1:0")?;
    to_resolver.connect(to)?;
    to_resolver.set_nonblocking(true)?;
    to_resolver.send(bytes)?;
    Ok(Question { to_resolver, asker, until: Instant::now() + UDP_WAIT })
}

fn connection(asker: TcpStream, to: SocketAddr) -> io::Result<Connection> {
    let resolver = TcpStream::connect_timeout(&to, Duration::from_secs(1))?;
    asker.set_nonblocking(true)?;
    resolver.set_nonblocking(true)?;
    Ok(Connection { asker, resolver, up: Half::default(), down: Half::default(), until: Instant::now() + TCP_WAIT })
}

/// Answers on the two sockets for as long as the process lives.
pub fn serve(inside: UdpSocket, listener: TcpListener) -> Res<()> {
    serve_to(inside, listener, THERE.parse().expect("an address"))
}

fn serve_to(inside: UdpSocket, listener: TcpListener, to: SocketAddr) -> Res<()> {
    inside.set_nonblocking(true).map_err(|e| format!("names: {e}"))?;
    listener.set_nonblocking(true).map_err(|e| format!("names: {e}"))?;
    // Both oldest first.
    let mut questions: Vec<Question> = Vec::new();
    let mut connections: Vec<Connection> = Vec::new();
    let mut buffer = vec![0; 65535];
    loop {
        let mut watched = vec![(inside.as_raw_fd(), libc::POLLIN), (listener.as_raw_fd(), libc::POLLIN)];
        watched.extend(questions.iter().map(|q| (q.to_resolver.as_raw_fd(), libc::POLLIN)));
        for c in &connections {
            let (up_in, up_out) = c.up.wants();
            let (down_in, down_out) = c.down.wants();
            watched.push((c.asker.as_raw_fd(), up_in | down_out));
            watched.push((c.resolver.as_raw_fd(), down_in | up_out));
        }
        // A file that nothing is waited for is left out, so that one whose
        // other end is gone does not turn the loop.
        for w in &mut watched {
            if w.1 == 0 {
                w.0 = -1;
            }
        }
        let now = Instant::now();
        let next = questions.iter().map(|q| q.until).chain(connections.iter().map(|c| c.until)).min();
        let wait = next.map_or(-1, |t| t.saturating_duration_since(now).as_millis() as i32 + 1);
        let got = sys::poll(&watched, wait)?;
        let now = Instant::now();

        let mut at = 2;
        questions.retain(|q| {
            let ready = got[at] != 0;
            at += 1;
            if ready {
                let mut answer = [0; 65535];
                if let Ok(n) = q.to_resolver.recv(&mut answer) {
                    let _ = inside.send_to(&answer[..n], q.asker);
                }
                return false;
            }
            q.until > now
        });
        connections.retain_mut(|c| {
            let ready = got[at] != 0 || got[at + 1] != 0;
            at += 2;
            if ready {
                let Connection { asker, resolver, up, down, .. } = c;
                if up.pass(asker, resolver).is_err() || down.pass(resolver, asker).is_err() {
                    return false;
                }
            }
            c.until > now && !(c.down.ended && c.down.held.is_empty())
        });

        if got[0] != 0 {
            // As many as there are places for, then the others' turn.
            for _ in 0..UDP_PLACES {
                let Ok((n, asker)) = inside.recv_from(&mut buffer) else { break };
                if questions.len() == UDP_PLACES {
                    questions.remove(0);
                }
                if let Ok(q) = question(&buffer[..n], asker, to) {
                    questions.push(q);
                }
            }
        }
        if got[1] != 0 {
            match listener.accept() {
                Ok((asker, _)) => {
                    if connections.len() == TCP_PLACES {
                        connections.remove(0);
                    }
                    if let Ok(c) = connection(asker, to) {
                        connections.push(c);
                    }
                }
                Err(_) => std::thread::sleep(Duration::from_millis(100)),
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A resolver that never answers names starting with `s`, and answers the
    /// others with what was asked.
    fn resolver() -> SocketAddr {
        let udp = UdpSocket::bind("127.0.0.1:0").unwrap();
        let at = udp.local_addr().unwrap();
        let tcp = TcpListener::bind(at).unwrap();
        std::thread::spawn(move || {
            let mut b = [0; 512];
            while let Ok((n, from)) = udp.recv_from(&mut b) {
                if b[0] != b's' {
                    udp.send_to(&b[..n], from).unwrap();
                }
            }
        });
        std::thread::spawn(move || {
            for s in tcp.incoming() {
                let s = s.unwrap();
                std::thread::spawn(move || io::copy(&mut &s, &mut &s));
            }
        });
        at
    }

    #[test]
    fn slow_questions_keep_no_new_one_out_and_a_connection_ends() {
        let to = resolver();
        let udp = UdpSocket::bind("127.0.0.1:0").unwrap();
        let tcp = TcpListener::bind(udp.local_addr().unwrap()).unwrap();
        let at = udp.local_addr().unwrap();
        std::thread::spawn(move || serve_to(udp, tcp, to));
        let ask = UdpSocket::bind("127.0.0.1:0").unwrap();
        ask.set_read_timeout(Some(Duration::from_secs(3))).unwrap();
        for _ in 0..UDP_PLACES + 10 {
            ask.send_to(b"slow", at).unwrap();
        }
        std::thread::sleep(Duration::from_millis(300));
        ask.send_to(b"quick", at).unwrap();
        let mut b = [0; 512];
        let n = ask.recv(&mut b).unwrap();
        assert_eq!(&b[..n], b"quick");

        let mut s = TcpStream::connect(at).unwrap();
        s.set_read_timeout(Some(TCP_WAIT + Duration::from_secs(5))).unwrap();
        s.write_all(b"over tcp").unwrap();
        s.read_exact(&mut b[..8]).unwrap();
        assert_eq!(&b[..8], b"over tcp");
        // Kept busy, it still ends when its time is over.
        let began = Instant::now();
        while s.write_all(b"x").is_ok() && s.read_exact(&mut b[..1]).is_ok() {
            std::thread::sleep(Duration::from_millis(500));
        }
        assert!(began.elapsed() <= TCP_WAIT + Duration::from_secs(2));
    }
}
