//! A client of com.rougeos.Media for the tests and for `play`: the opening,
//! the messages, and the pools, mapped to read and judged as a client should
//! judge them.
#![allow(dead_code)]

use std::collections::HashMap;
use std::io::{self, Write};
use std::os::fd::{AsRawFd, FromRawFd, OwnedFd};
use std::os::unix::net::UnixStream;
use std::time::Duration;

use rouge_media_protocol::{frame, Format, Picture, Reply, Request, REPLY_MAX};

/// A pool, mapped to read.
pub struct Pool {
    at: *const u8,
    size: usize,
    pub slot_size: usize,
    pub slots: u32,
    pub file: OwnedFd,
}

impl Drop for Pool {
    fn drop(&mut self) {
        // SAFETY: the mapping made in map(), undone once.
        unsafe { libc::munmap(self.at as *mut _, self.size) };
    }
}

impl Pool {
    fn map(file: OwnedFd, slots: u32, slot_size: u32) -> Pool {
        let size = slots as usize * slot_size as usize;
        // SAFETY: plain calls on a descriptor of ours.
        let (seals, length) = unsafe {
            (libc::fcntl(file.as_raw_fd(), libc::F_GET_SEALS), libc::lseek(file.as_raw_fd(), 0, libc::SEEK_END))
        };
        let wanted = libc::F_SEAL_SHRINK | libc::F_SEAL_GROW | libc::F_SEAL_FUTURE_WRITE;
        assert_eq!(seals & wanted, wanted, "the pool is not sealed: {seals:#x}");
        assert_eq!(length as usize, size, "the pool's size");
        // SAFETY: a new mapping of a file sealed against shrinking.
        let at = unsafe { libc::mmap(std::ptr::null_mut(), size, libc::PROT_READ, libc::MAP_SHARED, file.as_raw_fd(), 0) };
        assert_ne!(at, libc::MAP_FAILED);
        Pool { at: at.cast(), size, slot_size: slot_size as usize, slots, file }
    }

    /// Whether a writable mapping of the descriptor is refused.
    pub fn refuses_writers(&self) -> bool {
        // SAFETY: asks for a mapping, and undoes it if it was given.
        unsafe {
            let at = libc::mmap(std::ptr::null_mut(), self.size, libc::PROT_WRITE, libc::MAP_SHARED, self.file.as_raw_fd(), 0);
            if at == libc::MAP_FAILED {
                return true;
            }
            libc::munmap(at, self.size);
            false
        }
    }

    pub fn bytes(&self, offset: usize, size: usize) -> &[u8] {
        assert!(offset.checked_add(size).is_some_and(|end| end <= self.size), "outside the pool");
        // SAFETY: inside the mapping (checked).
        unsafe { std::slice::from_raw_parts(self.at.add(offset), size) }
    }
}

pub struct Client {
    pub socket: UnixStream,
    input: Vec<u8>,
    files: Vec<OwnedFd>,
    pub pools: HashMap<u32, Pool>,
}

pub const TIMEOUT: Duration = Duration::from_secs(20);

impl Client {
    pub fn new(socket: UnixStream) -> Client {
        socket.set_read_timeout(Some(TIMEOUT)).unwrap();
        Client { socket, input: Vec::new(), files: Vec::new(), pools: HashMap::new() }
    }

    /// Sends a call and reads its answer, the JSON text.
    pub fn call(&mut self, call: &str) -> Option<String> {
        self.socket.write_all(call.as_bytes()).ok()?;
        self.socket.write_all(&[0]).ok()?;
        self.answer()
    }

    /// Reads one answer of the opening.
    pub fn answer(&mut self) -> Option<String> {
        loop {
            if let Some(end) = self.input.iter().position(|&b| b == 0) {
                let text = String::from_utf8(self.input[..end].to_vec()).unwrap();
                self.input.drain(..=end);
                return Some(text);
            }
            if !matches!(self.receive(), Ok(true)) {
                return None;
            }
        }
    }

    pub fn open(&mut self, codec: &str, config: &[u8], width: u32, height: u32) -> String {
        self.call(&open_call(1, codec, config, width, height)).expect("an answer to Open")
    }

    pub fn send(&mut self, request: &Request) -> bool {
        let mut message = Vec::new();
        request.encode(&mut message);
        self.socket.write_all(&message).is_ok()
    }

    /// One `recvmsg`, with any descriptor that came. Ok(false): the end.
    fn receive(&mut self) -> io::Result<bool> {
        let mut data = vec![0u8; 1 << 16];
        let mut control = [0u64; 8];
        let mut part = libc::iovec { iov_base: data.as_mut_ptr().cast(), iov_len: data.len() };
        // SAFETY: an all-zero msghdr is a valid empty one.
        let mut message: libc::msghdr = unsafe { std::mem::zeroed() };
        message.msg_iov = &mut part;
        message.msg_iovlen = 1;
        message.msg_control = control.as_mut_ptr().cast();
        message.msg_controllen = std::mem::size_of_val(&control) as _;
        // SAFETY: buffers of ours that live through the call.
        let n = unsafe { libc::recvmsg(self.socket.as_raw_fd(), &mut message, libc::MSG_CMSG_CLOEXEC) };
        if n < 0 {
            return Err(io::Error::last_os_error());
        }
        // SAFETY: walks the headers the kernel wrote into our buffer.
        unsafe {
            let mut head = libc::CMSG_FIRSTHDR(&message);
            while !head.is_null() {
                if (*head).cmsg_level == libc::SOL_SOCKET && (*head).cmsg_type == libc::SCM_RIGHTS {
                    let fd = libc::CMSG_DATA(head).cast::<libc::c_int>().read_unaligned();
                    self.files.push(OwnedFd::from_raw_fd(fd));
                }
                head = libc::CMSG_NXTHDR(&message, head);
            }
        }
        self.input.extend_from_slice(&data[..n as usize]);
        Ok(n > 0)
    }

    /// The next message. Ok(None): the service closed. Err: nothing came in
    /// the socket's read time.
    pub fn next(&mut self) -> io::Result<Option<Reply>> {
        loop {
            if let Some((kind, body, size)) = frame(&self.input, REPLY_MAX).expect("a sound length") {
                let reply = Reply::decode(kind, body).expect("a message of the protocol");
                self.input.drain(..size);
                if let Reply::Pool { pool, slots, slot_size } = reply {
                    let file = self.files.remove(0);
                    self.pools.insert(pool, Pool::map(file, slots, slot_size));
                }
                return Ok(Some(reply));
            }
            match self.receive() {
                Ok(true) => {}
                Ok(false) => return Ok(None),
                Err(e) if e.kind() == io::ErrorKind::ConnectionReset => return Ok(None),
                Err(e) => return Err(e),
            }
        }
    }

    /// Whether `next` would give something within `wait` milliseconds.
    pub fn ready(&self, wait: i32) -> bool {
        if matches!(frame(&self.input, REPLY_MAX), Ok(Some(_))) {
            return true;
        }
        let mut poll = libc::pollfd { fd: self.socket.as_raw_fd(), events: libc::POLLIN, revents: 0 };
        // SAFETY: one pollfd of our own.
        unsafe { libc::poll(&mut poll, 1, wait) > 0 }
    }

    /// The pixels of a picture, planes close together, every place judged.
    pub fn pixels(&self, p: &Picture) -> Vec<u8> {
        let pool = &self.pools[&p.pool];
        assert!(p.slot < pool.slots);
        let sample = if p.format == Format::I420x10 { 2 } else { 1 };
        let mut out = Vec::new();
        for plane in 0..3 {
            let (w, h) = if plane == 0 { (p.width, p.height) } else { ((p.width + 1) / 2, (p.height + 1) / 2) };
            let row = w as usize * sample;
            assert!(p.strides[plane] as usize >= row);
            for y in 0..h as usize {
                let at = p.offsets[plane] as usize + y * p.strides[plane] as usize;
                let slot = p.slot as usize * pool.slot_size;
                assert!(at >= slot && at + row <= slot + pool.slot_size, "a row outside its slot");
                out.extend_from_slice(pool.bytes(at, row));
            }
        }
        out
    }
}

pub fn base64(bytes: &[u8]) -> String {
    const ABC: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let mut out = String::new();
    for c in bytes.chunks(3) {
        let n = (c[0] as u32) << 16 | (*c.get(1).unwrap_or(&0) as u32) << 8 | *c.get(2).unwrap_or(&0) as u32;
        for i in 0..4 {
            if i <= c.len() {
                out.push(ABC[(n >> (18 - 6 * i) & 63) as usize] as char);
            } else {
                out.push('=');
            }
        }
    }
    out
}

pub fn open_call(version: i64, codec: &str, config: &[u8], width: u32, height: u32) -> String {
    format!(
        r#"{{"method":"com.rougeos.Media.Open","parameters":{{"version":{version},"codec":"{codec}","config":"{}","width":{width},"height":{height}}},"upgrade":true}}"#,
        base64(config)
    )
}

/// The packets of an Annex B stream that has a delimiter before each picture
/// (H.264: NAL type 9; H.265: type 35).
pub fn access_units(stream: &[u8], is_hevc: bool) -> Vec<Vec<u8>> {
    let mut starts = Vec::new();
    for i in 0..stream.len().saturating_sub(3) {
        if stream[i..i + 3] == [0, 0, 1] {
            let kind = if is_hevc { stream[i + 3] >> 1 & 63 } else { stream[i + 3] & 31 };
            if kind == if is_hevc { 35 } else { 9 } {
                starts.push(if i > 0 && stream[i - 1] == 0 { i - 1 } else { i });
            }
        }
    }
    starts.push(stream.len());
    starts.windows(2).map(|w| stream[w[0]..w[1]].to_vec()).collect()
}

/// The frames of an ADTS stream, each with its header.
pub fn adts_frames(stream: &[u8]) -> Vec<Vec<u8>> {
    let mut out = Vec::new();
    let mut at = 0;
    while at + 7 <= stream.len() {
        let length = (usize::from(stream[at + 3]) & 3) << 11 | usize::from(stream[at + 4]) << 3 | usize::from(stream[at + 5]) >> 5;
        assert!(length >= 7 && at + length <= stream.len(), "not ADTS");
        out.push(stream[at..at + length].to_vec());
        at += length;
    }
    out
}
