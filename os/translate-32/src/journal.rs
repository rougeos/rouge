//! One line in the journal for each kind of request that a program makes and that is not translated: the
//! program's name and the number, and nothing of what it passed. At most twenty a program.
#![forbid(unsafe_code)]
use core::sync::atomic::{AtomicU64, Ordering};

use crate::errno::EINTR;
use crate::numbers as n;
use crate::own;
use crate::process;

const MOST_LINES: usize = 20;
/// What was told already, each as kind and number; 0 is a free place.
static TOLD: [AtomicU64; MOST_LINES] = [const { AtomicU64::new(0) }; MOST_LINES];

#[derive(Clone, Copy)]
enum Kind {
    Request = 1,
    DeviceRequest = 2,
    SocketOption = 3,
}

/// A request to the kernel, by its number.
pub fn refused_request(number: u32, name: &str) {
    if is_new(Kind::Request, number) {
        tell(&[b"request ", decimal(number, &mut [0; 10]), b" (", name.as_bytes(), b") is not translated"]);
    }
}

/// A request to a device, by its code.
pub fn refused_device_request(code: u32) {
    if is_new(Kind::DeviceRequest, code) {
        tell(&[b"device request ", hexadecimal(code, &mut [0; 10]), b" is not translated"]);
    }
}

/// An option of a socket, by its level and number.
pub fn refused_socket_option(level: u32, option: u32) {
    if is_new(Kind::SocketOption, level << 16 | option & 0xffff) {
        let (mut a, mut b) = ([0; 10], [0; 10]);
        tell(&[
            b"socket option ",
            decimal(level, &mut a),
            b"/",
            decimal(option, &mut b),
            b" is not translated",
        ]);
    }
}

fn is_new(kind: Kind, number: u32) -> bool {
    let key = (kind as u64) << 32 | number as u64;
    for place in &TOLD {
        match place.compare_exchange(0, key, Ordering::Relaxed, Ordering::Relaxed) {
            Ok(_) => return true,
            Err(there) if there == key => return false,
            Err(_) => {}
        }
    }
    false
}

/// A message under construction. What does not fit is left out.
struct Line {
    bytes: [u8; 512],
    length: usize,
}

impl Line {
    fn add(&mut self, bytes: &[u8]) {
        for &byte in bytes {
            if self.length < self.bytes.len() {
                self.bytes[self.length] = byte;
                self.length += 1;
            }
        }
    }
}

fn tell(what: &[&[u8]]) {
    const LOCAL: u16 = 1;
    const DATAGRAM: u32 = 2;
    const CLOSE_ON_EXEC: u32 = 0o2000000;
    const DO_NOT_WAIT: u32 = 0x40;
    const NO_SIGNAL: u32 = 0x4000;
    const JOURNAL: &[u8] = b"/run/systemd/journal/socket\0";

    let mut line = Line { bytes: [0; 512], length: 0 };
    line.add(b"SYSLOG_IDENTIFIER=rouge-translate-32\nPRIORITY=5\nMESSAGE=");
    for &byte in process::name() {
        // A name can hold anything, and a new line would begin a field of its own.
        line.add(&[if byte.is_ascii_graphic() { byte } else { b'?' }]);
    }
    line.add(b": ");
    for part in what {
        line.add(part);
    }
    line.add(b"\n");

    let mut address = [0u8; 2 + JOURNAL.len()];
    address[..2].copy_from_slice(&LOCAL.to_ne_bytes());
    address[2..].copy_from_slice(JOURNAL);
    // A socket among the program's files could be closed or replaced by another of its threads before we
    // are done with it, or go into a child. So a copy of the process sends: its files are a copy too. It
    // ends without a signal, and only who asks for such children is told of it.
    const OF_A_COPY: u32 = 0x8000_0000;
    match own!(n::CLONE, 0u32, 0u32, 0u32, 0u32, 0u32) {
        Ok(0) => {
            if let Ok(socket) = own!(n::SOCKET, LOCAL as u32, DATAGRAM | CLOSE_ON_EXEC, 0u32) {
                let flags = DO_NOT_WAIT | NO_SIGNAL;
                // Without a journal there is nobody to tell.
                let _ =
                    own!(n::SENDTO, socket, &line.bytes[..], line.length, flags, &address, address.len());
            }
            let _ = own!(n::EXIT_GROUP, 0u32);
        }
        Ok(copy) => while own!(n::WAIT4, copy, 0u32, OF_A_COPY, 0u32) == Err(EINTR) {},
        Err(_) => {}
    }
}

pub fn decimal(mut number: u32, room: &mut [u8; 10]) -> &[u8] {
    let mut at = room.len();
    loop {
        at -= 1;
        room[at] = b'0' + (number % 10) as u8;
        number /= 10;
        if number == 0 {
            return &room[at..];
        }
    }
}

fn hexadecimal(number: u32, room: &mut [u8; 10]) -> &[u8] {
    *room = *b"0x00000000";
    for (i, digit) in room[2..].iter_mut().enumerate() {
        *digit = b"0123456789abcdef"[(number >> (28 - 4 * i) & 15) as usize];
    }
    room
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn writes_numbers() {
        assert_eq!(decimal(0, &mut [0; 10]), b"0");
        assert_eq!(decimal(4_294_967_295, &mut [0; 10]), b"4294967295");
        assert_eq!(hexadecimal(0xc024_6400, &mut [0; 10]), b"0xc0246400");
    }

    #[test]
    fn tells_each_once_and_no_more_than_twenty() {
        assert!(is_new(Kind::Request, 5));
        assert!(!is_new(Kind::Request, 5));
        assert!(is_new(Kind::DeviceRequest, 5));
        let told = (100..200).filter(|&number| is_new(Kind::Request, number)).count();
        assert_eq!(told, MOST_LINES - 2);
    }
}
