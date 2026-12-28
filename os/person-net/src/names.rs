//! Names inside the person's network. The sockets listen inside it; the
//! questions go on to the computer's resolver, from the computer's network,
//! byte for byte. Nothing of a question is read.

use std::io;
use std::net::{Shutdown, SocketAddr, TcpListener, TcpStream, UdpSocket};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::Arc;
use std::time::Duration;

/// Where apps ask: the address their resolv.conf names.
pub const HERE: &str = "127.0.0.53:53";
/// The computer's resolver, where a program outside asks it too, so that names
/// it knows by itself (the hosts file, this computer's own, `.local`) are the
/// same inside. Its second address, 127.0.0.54, only passes questions on.
const THERE: &str = "127.0.0.53:53";

/// How many questions are on their way at once; more are dropped, as a busy
/// server drops them.
const UDP_AT_ONCE: usize = 64;
const TCP_AT_ONCE: usize = 16;
const WAIT: Duration = Duration::from_secs(5);

/// One of the places for a question, given back when it is answered.
struct Place(Arc<AtomicUsize>);

impl Place {
    fn take(of: &Arc<AtomicUsize>, most: usize) -> Option<Place> {
        if of.fetch_add(1, Ordering::SeqCst) < most {
            Some(Place(of.clone()))
        } else {
            of.fetch_sub(1, Ordering::SeqCst);
            None
        }
    }
}

impl Drop for Place {
    fn drop(&mut self) {
        self.0.fetch_sub(1, Ordering::SeqCst);
    }
}

fn ask(question: &[u8], to: SocketAddr) -> io::Result<Vec<u8>> {
    let s = UdpSocket::bind("127.0.0.1:0")?;
    s.connect(to)?;
    s.set_read_timeout(Some(WAIT))?;
    s.send(question)?;
    let mut answer = vec![0; 65535];
    let n = s.recv(&mut answer)?;
    answer.truncate(n);
    Ok(answer)
}

fn udp(inside: UdpSocket, to: SocketAddr) {
    let places = Arc::new(AtomicUsize::new(0));
    let mut question = vec![0; 65535];
    loop {
        let Ok((n, from)) = inside.recv_from(&mut question) else {
            std::thread::sleep(Duration::from_millis(100));
            continue;
        };
        let (Some(place), Ok(back)) = (Place::take(&places, UDP_AT_ONCE), inside.try_clone()) else { continue };
        let question = question[..n].to_vec();
        let _ = std::thread::Builder::new().stack_size(128 * 1024).spawn(move || {
            if let Ok(answer) = ask(&question, to) {
                let _ = back.send_to(&answer, from);
            }
            drop(place);
        });
    }
}

fn pass(mut from: TcpStream, mut to: TcpStream) {
    let _ = io::copy(&mut from, &mut to);
    let _ = to.shutdown(Shutdown::Write);
}

fn connect(asker: TcpStream, to: SocketAddr) -> io::Result<()> {
    let server = TcpStream::connect_timeout(&to, WAIT)?;
    for s in [&asker, &server] {
        s.set_read_timeout(Some(WAIT * 2))?;
        s.set_write_timeout(Some(WAIT * 2))?;
    }
    let (asker2, server2) = (asker.try_clone()?, server.try_clone()?);
    let answers = std::thread::Builder::new().stack_size(128 * 1024).spawn(move || pass(server2, asker2))?;
    pass(asker, server);
    let _ = answers.join();
    Ok(())
}

fn tcp(inside: TcpListener, to: SocketAddr) {
    let places = Arc::new(AtomicUsize::new(0));
    loop {
        let Ok((asker, _)) = inside.accept() else {
            std::thread::sleep(Duration::from_millis(100));
            continue;
        };
        let Some(place) = Place::take(&places, TCP_AT_ONCE) else { continue };
        let _ = std::thread::Builder::new().stack_size(128 * 1024).spawn(move || {
            let _ = connect(asker, to);
            drop(place);
        });
    }
}

/// Answers on the two sockets for as long as the process lives.
pub fn serve(udp_socket: UdpSocket, tcp_socket: TcpListener) {
    let to: SocketAddr = THERE.parse().expect("an address");
    std::thread::spawn(move || tcp(tcp_socket, to));
    udp(udp_socket, to);
}
