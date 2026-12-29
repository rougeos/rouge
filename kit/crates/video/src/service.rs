//! The client of the system's video and AAC decoder (com.rougeos.Media; T2628, D479): one connection a
//! stream. The messages and the rules of a stream are the base's own file, taken as it is.
//!
//! One thread drives a [`Stream`], a pipeline's streaming thread, never one of an app's interface. It
//! reads while it writes, and every wait of it ends: by a [`Wake`], or when the decoder says nothing
//! for [`PATIENCE`]. The decoder is trusted no further than the protocol: a pool is checked before it
//! is mapped, a picture before a byte of it is read, and what breaks a rule ends the stream.

use std::collections::VecDeque;
use std::io;
use std::os::fd::{AsRawFd, FromRawFd, OwnedFd};
use std::os::unix::net::UnixStream;
use std::path::Path;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::{Duration, Instant};

#[allow(dead_code, clippy::all)]
#[path = "../../../../os/services/media/protocol/src/lib.rs"]
pub mod protocol;

use protocol::{Format, Picture, Refusal, Reply, Request};

/// How long the decoder may say nothing while an answer of its is waited for.
pub const PATIENCE: Duration = Duration::from_secs(10);
/// The most bytes of a slot: the largest picture at 10 bits, with room.
const SLOT_MAX: u64 = 32 << 20;
/// The longest answer of the opening.
const ANSWER_MAX: usize = 64 << 10;

/// Why there is no stream, or no more of it.
#[derive(Debug, PartialEq, Eq)]
pub enum Fail {
    /// No decoder on this computer.
    Absent,
    /// The app's share of streams is used up, or the decoder takes no more callers.
    Busy,
    /// The decoder does not decode this stream: its format, profile or size.
    Unsupported(String),
    /// The connection ended, or said what the protocol does not allow, or said nothing.
    Broken(&'static str),
    /// The [`Wake`] was used: a seek, or the end.
    Woken,
}

/// Ends the waits of a stream, from any thread.
pub struct Wake {
    event: OwnedFd,
    is_flushing: AtomicBool,
    is_stopped: AtomicBool,
}

impl Wake {
    pub fn new() -> io::Result<Arc<Wake>> {
        // SAFETY: a new descriptor, ours.
        let event = unsafe { libc::eventfd(0, libc::EFD_CLOEXEC | libc::EFD_NONBLOCK) };
        if event < 0 {
            return Err(io::Error::last_os_error());
        }
        // SAFETY: as above.
        let event = unsafe { OwnedFd::from_raw_fd(event) };
        Ok(Arc::new(Wake { event, is_flushing: AtomicBool::new(false), is_stopped: AtomicBool::new(false) }))
    }

    fn ring(&self) {
        let one = 1u64;
        // SAFETY: eight bytes into an eventfd.
        unsafe { libc::write(self.event.as_raw_fd(), (&raw const one).cast(), 8) };
    }

    /// A seek has begun (`true`), or its flush is over.
    pub fn flushing(&self, is_flushing: bool) {
        self.is_flushing.store(is_flushing, Ordering::SeqCst);
        if is_flushing {
            self.ring();
        } else {
            let mut count = 0u64;
            // SAFETY: eight bytes out of an eventfd that does not block.
            unsafe { libc::read(self.event.as_raw_fd(), (&raw mut count).cast(), 8) };
            if self.is_stopped.load(Ordering::SeqCst) {
                self.ring();
            }
        }
    }

    /// Every wait ends, now and from now on.
    pub fn stop(&self) {
        self.is_stopped.store(true, Ordering::SeqCst);
        self.ring();
    }

    pub fn is_woken(&self) -> bool {
        self.is_flushing.load(Ordering::SeqCst) || self.is_stopped.load(Ordering::SeqCst)
    }
}

/// A pool, mapped to read.
struct Pool {
    number: u32,
    at: *const u8,
    size: usize,
    slots: u32,
    slot_size: usize,
    /// A bit for each slot whose picture is not yet released.
    held: u32,
}

impl Drop for Pool {
    fn drop(&mut self) {
        // SAFETY: the mapping of `map`, undone once.
        unsafe { libc::munmap(self.at.cast_mut().cast(), self.size) };
    }
}

impl Pool {
    fn map(file: &OwnedFd, number: u32, slots: u32, slot_size: u32) -> Result<Pool, Fail> {
        let size = u64::from(slots) * u64::from(slot_size);
        if slots == 0 || slots > protocol::POOL_SLOTS || slot_size == 0 || u64::from(slot_size) > SLOT_MAX {
            return Err(Fail::Broken("a pool of a size that cannot be"));
        }
        // SAFETY: plain calls on a descriptor of ours.
        let (seals, length) = unsafe {
            let mut stat: libc::stat = std::mem::zeroed();
            let length = if libc::fstat(file.as_raw_fd(), &mut stat) == 0 { stat.st_size } else { -1 };
            (libc::fcntl(file.as_raw_fd(), libc::F_GET_SEALS), length)
        };
        let is_sealed = seals >= 0
            && seals & libc::F_SEAL_SHRINK != 0
            && seals & libc::F_SEAL_GROW != 0
            && seals & (libc::F_SEAL_WRITE | libc::F_SEAL_FUTURE_WRITE) != 0;
        if !is_sealed {
            return Err(Fail::Broken("a pool that is not sealed"));
        }
        if u64::try_from(length).map_or(true, |length| length < size) {
            return Err(Fail::Broken("a pool shorter than it says"));
        }
        let size = size as usize;
        // SAFETY: a new mapping to read, of a file that cannot shrink.
        let at = unsafe { libc::mmap(std::ptr::null_mut(), size, libc::PROT_READ, libc::MAP_SHARED, file.as_raw_fd(), 0) };
        if at == libc::MAP_FAILED {
            return Err(Fail::Broken("a pool that cannot be mapped"));
        }
        Ok(Pool { number, at: at.cast(), size, slots, slot_size: slot_size as usize, held: 0 })
    }

    fn bytes(&self) -> &[u8] {
        // SAFETY: the whole mapping, which lives as long as the pool. What the decoder writes into a slot
        // that is held would make a wrong picture and nothing else.
        unsafe { std::slice::from_raw_parts(self.at, self.size) }
    }
}

/// The planes of a picture, each from its first byte to the end of its last row.
pub struct Planes<'a> {
    pub data: [&'a [u8]; 3],
    pub strides: [usize; 3],
}

/// Whether every row of the picture lies in its slot.
fn places(picture: &Picture, slot_size: usize) -> Result<[(usize, usize); 3], Fail> {
    let bad = Fail::Broken("a picture outside its slot");
    let (width, height) = (u64::from(picture.width), u64::from(picture.height));
    if width == 0 || height == 0 || width.max(height) > u64::from(protocol::SIDE_LONG) || width.min(height) > u64::from(protocol::SIDE_SHORT) {
        return Err(Fail::Broken("a picture of a size that cannot be"));
    }
    let sample = if picture.format == Format::I420x10 { 2 } else { 1 };
    let start = u64::from(picture.slot) * slot_size as u64;
    let end = start + slot_size as u64;
    let mut out = [(0, 0); 3];
    for (plane, place) in out.iter_mut().enumerate() {
        let (row, rows) = if plane == 0 { (width * sample, height) } else { (width.div_ceil(2) * sample, height.div_ceil(2)) };
        let (offset, stride) = (u64::from(picture.offsets[plane]), u64::from(picture.strides[plane]));
        let last = offset + stride * (rows - 1) + row;
        if stride < row || offset < start || last > end {
            return Err(bad);
        }
        *place = (offset as usize, last as usize);
    }
    Ok(out)
}

/// What the decoder gave, in its order.
pub enum Output {
    /// Its slot is held until [`Stream::read`].
    Picture(Picture),
    Sound { pts: i64, rate: u32, channels: u32, layout: u64, samples: Vec<u8> },
}

pub struct Stream {
    socket: UnixStream,
    wake: Arc<Wake>,
    input: Vec<u8>,
    output: Vec<u8>,
    files: VecDeque<OwnedFd>,
    pools: Vec<Pool>,
    ready: VecDeque<Output>,
    /// Pictures from before a seek, to be released once all that was read with them was seen: a slot that
    /// comes twice is told then too.
    stale: Vec<Picture>,
    /// Packets sent and not yet taken.
    ahead: usize,
    number: u32,
    /// A flush whose answer has not come: all before it is dropped.
    awaited: Option<u32>,
    /// `Drain`s sent and not yet answered: each one after packets has its own `Drained`.
    drains: usize,
    /// A packet went since the last `Drain`: another one is owed an answer of its own.
    has_packets: bool,
    /// `Open` was granted, and binary messages follow.
    is_open: bool,
    /// What ends the stream, once all that came before it was taken.
    failed: Option<Fail>,
}

// SAFETY: the mappings are the stream's own, and read through `&self` only.
unsafe impl Send for Stream {}

impl Stream {
    /// Connects and opens a stream of `codec` (`h264`, `hevc`, `aac`), whose codec data is `config`.
    pub fn open(path: &Path, wake: Arc<Wake>, codec: &str, config: &[u8], width: u32, height: u32) -> Result<Stream, Fail> {
        if config.len() > protocol::CONFIG_MAX {
            return Err(Fail::Unsupported("size".to_string()));
        }
        let socket = UnixStream::connect(path).map_err(|e| match e.kind() {
            io::ErrorKind::NotFound | io::ErrorKind::ConnectionRefused | io::ErrorKind::PermissionDenied => Fail::Absent,
            _ => Fail::Busy,
        })?;
        Stream::over(socket, wake, codec, config, width, height)
    }

    pub(crate) fn over(socket: UnixStream, wake: Arc<Wake>, codec: &str, config: &[u8], width: u32, height: u32) -> Result<Stream, Fail> {
        socket.set_nonblocking(true).map_err(|_| Fail::Broken("a socket"))?;
        let mut stream = Stream {
            socket,
            wake,
            input: Vec::new(),
            output: Vec::new(),
            files: VecDeque::new(),
            pools: Vec::new(),
            ready: VecDeque::new(),
            stale: Vec::new(),
            ahead: 0,
            number: 0,
            awaited: None,
            drains: 0,
            has_packets: false,
            is_open: false,
            failed: None,
        };
        let call = serde_json::json!({
            "method": "com.rougeos.Media.Open",
            "parameters": {"version": protocol::VERSION, "codec": codec, "config": base64(config), "width": width, "height": height},
            "upgrade": true,
        });
        stream.output.extend_from_slice(call.to_string().as_bytes());
        stream.output.push(0);
        stream.answer()?;
        stream.is_open = true;
        stream.parse()?;
        Ok(stream)
    }

    /// The reply to `Open`, up to its zero byte.
    fn answer(&mut self) -> Result<(), Fail> {
        let until = Instant::now() + PATIENCE;
        let end = loop {
            if let Some(end) = self.input.iter().position(|b| *b == 0) {
                break end;
            }
            if self.input.len() > ANSWER_MAX {
                return Err(Fail::Broken("an answer with no end"));
            }
            // A connection past the socket's limit is closed with no reply.
            if let Some(Fail::Broken(_)) = self.failed {
                return Err(if self.input.is_empty() { Fail::Busy } else { Fail::Broken("half an answer") });
            }
            if Instant::now() > until {
                return Err(Fail::Broken("no answer"));
            }
            self.exchange(Some(until.saturating_duration_since(Instant::now())))?;
        };
        let answer: serde_json::Value = serde_json::from_slice(&self.input[..end]).map_err(|_| Fail::Broken("an answer that is not JSON"))?;
        self.input.drain(..=end);
        match answer["error"].as_str() {
            None if answer["parameters"]["version"] == protocol::VERSION => Ok(()),
            Some("com.rougeos.Media.Busy") => Err(Fail::Busy),
            Some("com.rougeos.Media.Unsupported") => Err(Fail::Unsupported(answer["parameters"]["reason"].as_str().unwrap_or("").to_string())),
            _ => Err(Fail::Broken("the opening was refused")),
        }
    }

    /// Whether another packet may be sent.
    pub fn can_send(&self) -> bool {
        self.ahead < protocol::PACKETS_AHEAD
    }

    pub fn packet(&mut self, pts: i64, data: &[u8]) -> Result<(), Fail> {
        if data.is_empty() || data.len() > protocol::PACKET_MAX {
            return Err(Fail::Unsupported("size".to_string()));
        }
        self.ahead += 1;
        self.has_packets = true;
        Request::Packet { pts, data: data.to_vec() }.encode(&mut self.output);
        self.exchange(None)
    }

    /// No more packets for now: what is held back comes, and then [`Stream::is_drained`].
    pub fn drain(&mut self) -> Result<(), Fail> {
        // Several with no packet between them have one answer, so one is sent.
        if self.drains == 0 || self.has_packets {
            self.drains += 1;
            self.has_packets = false;
            Request::Drain.encode(&mut self.output);
        }
        self.exchange(None)
    }

    pub fn is_drained(&self) -> bool {
        self.drains == 0 && self.ready.is_empty()
    }

    /// Whether all that was asked has left.
    pub fn is_sent(&self) -> bool {
        self.output.is_empty()
    }

    /// Forgets all that was sent: nothing that came of it is given from now on.
    pub fn flush(&mut self) -> Result<(), Fail> {
        for output in std::mem::take(&mut self.ready) {
            if let Output::Picture(picture) = output {
                self.release(&picture);
            }
        }
        self.number = self.number.wrapping_add(1);
        self.awaited = Some(self.number);
        // A `Drain` still waiting is dropped with the packets before the flush.
        self.drains = 0;
        Request::Flush { number: self.number }.encode(&mut self.output);
        self.exchange(None)
    }

    /// The next of what has come.
    pub fn take(&mut self) -> Option<Output> {
        self.ready.pop_front()
    }

    /// Gives `read` the planes of a picture of [`Stream::take`], and releases it.
    pub fn read<R>(&mut self, picture: &Picture, read: impl FnOnce(Planes<'_>) -> R) -> Result<R, Fail> {
        let pool = self.pools.iter().find(|p| p.number == picture.pool).ok_or(Fail::Broken("a picture of no pool"))?;
        let [y, u, v] = places(picture, pool.slot_size)?;
        let bytes = pool.bytes();
        let data = [&bytes[y.0..y.1], &bytes[u.0..u.1], &bytes[v.0..v.1]];
        let strides = picture.strides.map(|s| s as usize);
        let out = read(Planes { data, strides });
        self.release(picture);
        self.exchange(None)?;
        Ok(out)
    }

    fn release(&mut self, picture: &Picture) {
        if let Some(pool) = self.pools.iter_mut().find(|p| p.number == picture.pool) {
            pool.held &= !(1 << picture.slot);
            Request::Release { pool: picture.pool, slot: picture.slot }.encode(&mut self.output);
        }
    }

    /// Waits for the decoder to say something.
    pub fn wait(&mut self) -> Result<(), Fail> {
        if !self.ready.is_empty() {
            return Ok(());
        }
        self.exchange(Some(PATIENCE))
    }

    /// Writes what it can and reads what is there, waiting at most `wait` for either.
    fn exchange(&mut self, wait: Option<Duration>) -> Result<(), Fail> {
        if self.wake.is_woken() {
            return Err(Fail::Woken);
        }
        if let Some(Fail::Broken(why)) = self.failed {
            // All that came before the end is taken first.
            return if self.ready.is_empty() { Err(Fail::Broken(why)) } else { Ok(()) };
        }
        let writes = if self.output.is_empty() { 0 } else { libc::POLLOUT };
        let mut polled = [
            libc::pollfd { fd: self.socket.as_raw_fd(), events: libc::POLLIN | writes, revents: 0 },
            libc::pollfd { fd: self.wake.event.as_raw_fd(), events: libc::POLLIN, revents: 0 },
        ];
        let millis = wait.map_or(0, |w| w.as_millis().min(60_000) as i32);
        // SAFETY: two pollfds of our own.
        let count = unsafe { libc::poll(polled.as_mut_ptr(), 2, millis) };
        if self.wake.is_woken() {
            return Err(Fail::Woken);
        }
        if count == 0 && wait.is_some() {
            return Err(Fail::Broken("no answer"));
        }
        if polled[0].revents & libc::POLLOUT != 0 {
            self.write();
        }
        if polled[0].revents & (libc::POLLIN | libc::POLLHUP | libc::POLLERR) != 0 {
            self.receive();
            self.parse()?;
        }
        Ok(())
    }

    fn write(&mut self) {
        // SAFETY: the bytes of our own buffer.
        let sent = unsafe { libc::send(self.socket.as_raw_fd(), self.output.as_ptr().cast(), self.output.len(), libc::MSG_NOSIGNAL) };
        match usize::try_from(sent) {
            Ok(sent) => drop(self.output.drain(..sent)),
            // The reading side says why it ended.
            Err(_) if io::Error::last_os_error().kind() != io::ErrorKind::WouldBlock => self.output.clear(),
            Err(_) => {}
        }
    }

    /// One `recvmsg`, with any descriptors that came.
    fn receive(&mut self) {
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
        let count = unsafe { libc::recvmsg(self.socket.as_raw_fd(), &mut message, libc::MSG_CMSG_CLOEXEC) };
        let Ok(count) = usize::try_from(count) else {
            if io::Error::last_os_error().kind() != io::ErrorKind::WouldBlock {
                self.failed = Some(Fail::Broken("the connection failed"));
            }
            return;
        };
        // SAFETY: walks the headers that the kernel wrote into our buffer; each descriptor is owned once.
        unsafe {
            let mut head = libc::CMSG_FIRSTHDR(&message);
            while !head.is_null() {
                if (*head).cmsg_level == libc::SOL_SOCKET && (*head).cmsg_type == libc::SCM_RIGHTS {
                    let bytes = (*head).cmsg_len as usize - libc::CMSG_LEN(0) as usize;
                    for i in 0..bytes / std::mem::size_of::<libc::c_int>() {
                        let fd = libc::CMSG_DATA(head).cast::<libc::c_int>().add(i).read_unaligned();
                        self.files.push_back(OwnedFd::from_raw_fd(fd));
                    }
                }
                head = libc::CMSG_NXTHDR(&message, head);
            }
        }
        if count == 0 {
            self.failed = Some(Fail::Broken("the connection ended"));
        }
        self.input.extend_from_slice(&data[..count]);
    }

    /// Acts on every whole message read so far.
    fn parse(&mut self) -> Result<(), Fail> {
        // Before the reply to `Open` the bytes are JSON.
        if !self.is_open {
            return Ok(());
        }
        let mut used = 0;
        let result = loop {
            let (reply, size) = match protocol::frame(&self.input[used..], protocol::REPLY_MAX) {
                Ok(Some((kind, body, size))) => (Reply::decode(kind, body), size),
                Ok(None) => break Ok(()),
                Err(_) => break Err(Fail::Broken("a length that cannot be")),
            };
            used += size;
            let Ok(reply) = reply else { break Err(Fail::Broken("not a message of the protocol")) };
            if let Err(fail) = self.reply(reply) {
                break Err(fail);
            }
        };
        self.input.drain(..used);
        for picture in std::mem::take(&mut self.stale) {
            self.release(&picture);
        }
        // No message brings more than one descriptor, and a descriptor comes with its message's first byte.
        if self.files.len() > protocol::POOLS_MAX {
            return Err(Fail::Broken("descriptors that nothing asked for"));
        }
        result
    }

    /// Takes in a pool: its descriptor, which came with it, and its checks. All of that is here, so that
    /// who makes the pools may change.
    fn take_pool(&mut self, number: u32, slots: u32, slot_size: u32) -> Result<(), Fail> {
        let file = self.files.pop_front().ok_or(Fail::Broken("a pool with no descriptor"))?;
        if self.pools.iter().any(|p| p.number == number) {
            return Err(Fail::Broken("a pool's number twice"));
        }
        // An older one that nothing holds is gone.
        self.pools.retain(|p| p.held != 0);
        if self.pools.len() >= protocol::POOLS_MAX {
            return Err(Fail::Broken("too many pools"));
        }
        self.pools.push(Pool::map(&file, number, slots, slot_size)?);
        Ok(())
    }

    fn reply(&mut self, reply: Reply) -> Result<(), Fail> {
        let is_stale = self.awaited.is_some();
        match reply {
            Reply::Taken => self.ahead = self.ahead.checked_sub(1).ok_or(Fail::Broken("a packet taken that was not sent"))?,
            Reply::Pool { pool, slots, slot_size } => self.take_pool(pool, slots, slot_size)?,
            Reply::Picture(picture) => {
                let pool = self.pools.iter_mut().find(|p| p.number == picture.pool).ok_or(Fail::Broken("a picture of no pool"))?;
                if picture.slot >= pool.slots || pool.held & (1 << picture.slot) != 0 {
                    return Err(Fail::Broken("a picture in a slot that is not free"));
                }
                places(&picture, pool.slot_size)?;
                pool.held |= 1 << picture.slot;
                if is_stale {
                    self.stale.push(picture);
                } else {
                    self.ready.push_back(Output::Picture(picture));
                }
            }
            Reply::Sound { pts, rate, channels, layout, samples } => {
                let step = channels as usize * 4;
                if channels == 0 || channels > protocol::CHANNELS_MAX || rate == 0 || rate > 384_000 || samples.is_empty() || !samples.len().is_multiple_of(step) {
                    return Err(Fail::Broken("sound that cannot be"));
                }
                if !is_stale {
                    self.ready.push_back(Output::Sound { pts, rate, channels, layout, samples });
                }
            }
            Reply::Drained => {
                if !is_stale {
                    self.drains = self.drains.saturating_sub(1);
                }
            }
            // The one of an earlier seek says nothing of this one.
            Reply::Flushed { number } => {
                if self.awaited == Some(number) {
                    self.awaited = None;
                }
            }
            // The picture of a damaged packet comes as the decoder made it, or not at all.
            Reply::Damaged { .. } => {}
            Reply::Unsupported { reason } => return Err(Fail::Unsupported(reason.name().to_string())),
            Reply::Refused { code: Refusal::UnknownSlot } => {}
            Reply::Refused { .. } => return Err(Fail::Broken("the decoder refused a message")),
        }
        Ok(())
    }
}

/// Standard base64 with its padding.
fn base64(bytes: &[u8]) -> String {
    const ABC: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let mut out = String::new();
    for c in bytes.chunks(3) {
        let n = u32::from(c[0]) << 16 | u32::from(*c.get(1).unwrap_or(&0)) << 8 | u32::from(*c.get(2).unwrap_or(&0));
        for i in 0..4 {
            out.push(if i <= c.len() { ABC[(n >> (18 - 6 * i) & 63) as usize] as char } else { '=' });
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use std::io::{Read as _, Write as _};

    use super::*;

    const GRANTED: &[u8] = b"{\"parameters\":{\"version\":1}}\0";

    /// A stream over a pair of sockets, the other end as `stand_in` has it on a thread of its own.
    fn with(stand_in: impl FnOnce(UnixStream) + Send + 'static) -> (Result<Stream, Fail>, std::thread::JoinHandle<()>) {
        let (ours, theirs) = UnixStream::pair().unwrap();
        let thread = std::thread::spawn(move || stand_in(theirs));
        (Stream::over(ours, Wake::new().unwrap(), "h264", &[1], 64, 64), thread)
    }

    fn say(socket: &mut UnixStream, replies: &[Reply]) {
        let mut bytes = Vec::new();
        replies.iter().for_each(|reply| reply.encode(&mut bytes));
        socket.write_all(&bytes).unwrap();
    }

    /// The call and then messages, until `wanted` requests that are not the call have come.
    fn hear(socket: &mut UnixStream, input: &mut Vec<u8>, wanted: usize) -> Vec<Request> {
        let mut heard = Vec::new();
        while heard.len() < wanted {
            while let Ok(Some((kind, body, size))) = protocol::frame(input, protocol::REQUEST_MAX) {
                heard.push(Request::decode(kind, body).unwrap());
                input.drain(..size);
            }
            if heard.len() < wanted {
                let mut part = [0; 4096];
                let count = socket.read(&mut part).unwrap();
                assert!(count > 0, "closed after {heard:?}");
                input.extend_from_slice(&part[..count]);
            }
        }
        heard
    }

    fn grant(socket: &mut UnixStream) -> Vec<u8> {
        let mut input = Vec::new();
        while !input.contains(&0) {
            let mut part = [0; 4096];
            let count = socket.read(&mut part).unwrap();
            input.extend_from_slice(&part[..count]);
        }
        let end = input.iter().position(|b| *b == 0).unwrap();
        input.drain(..=end);
        socket.write_all(GRANTED).unwrap();
        input
    }

    #[test]
    fn busy_is_read_also_when_the_call_could_not_be_written() {
        let (ours, mut theirs) = UnixStream::pair().unwrap();
        theirs.write_all(b"{\"error\":\"com.rougeos.Media.Busy\",\"parameters\":{}}\0").unwrap();
        drop(theirs);
        let opened = Stream::over(ours, Wake::new().unwrap(), "h264", &[1], 64, 64);
        assert_eq!(opened.err(), Some(Fail::Busy));
    }

    #[test]
    fn each_drain_after_packets_has_its_own_answer() {
        let (go, heard) = std::sync::mpsc::channel::<()>();
        let (opened, thread) = with(move |mut socket| {
            let mut input = grant(&mut socket);
            let requests = hear(&mut socket, &mut input, 4);
            assert!(matches!(requests[..], [Request::Packet { .. }, Request::Drain, Request::Packet { .. }, Request::Drain]), "{requests:?}");
            say(&mut socket, &[Reply::Taken, Reply::Taken, Reply::Drained]);
            heard.recv().unwrap();
            say(&mut socket, &[Reply::Drained]);
            heard.recv().unwrap();
        });
        let mut stream = opened.unwrap();
        stream.packet(0, &[1]).unwrap();
        stream.drain().unwrap();
        // With no packet between them: one.
        stream.drain().unwrap();
        stream.packet(1, &[1]).unwrap();
        stream.drain().unwrap();
        while stream.ahead > 0 {
            stream.wait().unwrap();
        }
        assert!(!stream.is_drained(), "one answer of two");
        go.send(()).unwrap();
        while !stream.is_drained() {
            stream.wait().unwrap();
        }
        go.send(()).unwrap();
        thread.join().unwrap();
    }

    #[test]
    fn the_end_of_a_stream_ends_what_is_owed() {
        let (opened, thread) = with(|mut socket| {
            let mut input = grant(&mut socket);
            // Never a `Taken`.
            hear(&mut socket, &mut input, protocol::PACKETS_AHEAD);
        });
        let mut stream = opened.unwrap();
        for _ in 0..protocol::PACKETS_AHEAD {
            stream.packet(0, &[1]).unwrap();
        }
        thread.join().unwrap();
        let start = Instant::now();
        let fail = loop {
            assert!(!stream.can_send() && start.elapsed() < Duration::from_secs(2), "the end of the stream was not seen");
            if let Err(fail) = stream.wait() {
                break fail;
            }
        };
        assert!(matches!(fail, Fail::Broken(why) if why != "no answer") && start.elapsed() < Duration::from_secs(2), "{fail:?} after {:?}", start.elapsed());
    }
}
