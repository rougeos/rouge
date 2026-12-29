//! The client of the system's video and AAC decoder (com.rougeos.Media; T2628, D479): one connection a
//! stream. The messages and the rules of a stream are the base's own file, taken as it is.
//!
//! One thread drives a [`Stream`], a pipeline's streaming thread, never one of an app's interface. It
//! reads while it writes, and every wait of it ends: by a [`Wake`], or when the decoder says nothing
//! for [`PATIENCE`]. The memory that pictures come in is the app's own, made when the decoder asks. The
//! decoder is trusted no further than the protocol: what it asks for is held to limits before any memory
//! is made, its seals are seen before a byte is read, a picture's place is checked, nothing but pixels is
//! read from the memory, and what breaks a rule ends the stream.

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
/// The most bytes of a slot. The largest picture, 4096 by 2304 at 10 bits, takes 27 MiB.
const SLOT_MAX: u64 = 32 << 20;
/// The most bytes of a pool, so of one `NeedPool`: 192 MiB. [`protocol::POOLS_MAX`] may be held at once.
const POOL_BYTES_MAX: u64 = protocol::POOL_SLOTS as u64 * SLOT_MAX;
/// `NeedPool`s with no picture between them: the first, and twice again for memory that is in swap.
const ASKS_MAX: u32 = 3;
/// The pause before a connection that was closed with no answer is made once more.
const AGAIN: Duration = Duration::from_millis(500);
/// `memfd_create`'s flag for memory that nothing is run from.
const MFD_NOEXEC_SEAL: libc::c_uint = 8;
/// The longest answer of the opening.
const ANSWER_MAX: usize = 64 << 10;

/// Why there is no stream, or no more of it.
#[derive(Debug, PartialEq, Eq)]
pub enum Fail {
    /// No decoder on this computer.
    Absent,
    /// The app's share of streams is used up: the decoder's own word.
    Busy,
    /// The connection closed before any answer: too many streams of the person's are open, or the decoder
    /// could not start. [`Stream::open`] tries once more and then gives [`Fail::Absent`].
    Closed,
    /// The machine has no room for the pictures' memory.
    NoMemory,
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
    /// Rung by a stop alone: what an opening waits on, which a seek does not end.
    end: OwnedFd,
    is_flushing: AtomicBool,
    is_stopped: AtomicBool,
}

impl Wake {
    pub fn new() -> io::Result<Arc<Wake>> {
        let new = || {
            // SAFETY: a new descriptor, ours.
            let event = unsafe { libc::eventfd(0, libc::EFD_CLOEXEC | libc::EFD_NONBLOCK) };
            // SAFETY: as above.
            if event < 0 { Err(io::Error::last_os_error()) } else { Ok(unsafe { OwnedFd::from_raw_fd(event) }) }
        };
        Ok(Arc::new(Wake { event: new()?, end: new()?, is_flushing: AtomicBool::new(false), is_stopped: AtomicBool::new(false) }))
    }

    fn ring(&self) {
        ring(&self.event);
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
        ring(&self.end);
    }

    /// Waits for `time`, or until a stop. False: stopped.
    fn pause(&self, time: Duration) -> bool {
        let mut polled = libc::pollfd { fd: self.end.as_raw_fd(), events: libc::POLLIN, revents: 0 };
        // SAFETY: one pollfd of our own.
        unsafe { libc::poll(&mut polled, 1, time.as_millis() as i32) };
        !self.is_stopped.load(Ordering::SeqCst)
    }

    pub fn is_woken(&self) -> bool {
        self.is_flushing.load(Ordering::SeqCst) || self.is_stopped.load(Ordering::SeqCst)
    }
}

fn ring(event: &OwnedFd) {
    let one = 1u64;
    // SAFETY: eight bytes into an eventfd.
    unsafe { libc::write(event.as_raw_fd(), (&raw const one).cast(), 8) };
}

/// The memory of pictures: the app's own, which the decoder writes into and this program only reads.
struct Pool {
    number: u32,
    at: *const u8,
    size: usize,
    slots: u32,
    slot_size: usize,
    /// A bit for each slot whose picture is not yet released.
    held: u32,
    /// Another pool has been asked for: no picture comes into this one, which goes with its last release.
    is_retired: bool,
    /// Until the decoder's seals have been seen.
    file: Option<OwnedFd>,
}

impl Drop for Pool {
    fn drop(&mut self) {
        // SAFETY: the mapping of `make`, undone once.
        unsafe { libc::munmap(self.at.cast_mut().cast(), self.size) };
    }
}

impl Pool {
    /// The memory that a `NeedPool` asks for, all of it taken now, so that a machine with no room says so
    /// here and not by a signal later.
    fn make(number: u32, slots: u32, slot_size: u32) -> Result<Pool, Fail> {
        let size = u64::from(slots).checked_mul(u64::from(slot_size)).filter(|size| *size <= POOL_BYTES_MAX);
        let Some(size) = size.filter(|_| slots != 0 && slots <= protocol::POOL_SLOTS && slot_size != 0 && u64::from(slot_size) <= SLOT_MAX) else {
            return Err(Fail::Broken("a pool of a size that cannot be"));
        };
        let length = size as libc::off_t;
        // SAFETY: a new descriptor, ours, and plain calls on it; then a new mapping to read.
        unsafe {
            let fd = libc::memfd_create(c"kit-video-pool".as_ptr(), libc::MFD_CLOEXEC | libc::MFD_ALLOW_SEALING | MFD_NOEXEC_SEAL);
            if fd < 0 {
                return Err(Fail::NoMemory);
            }
            let file = OwnedFd::from_raw_fd(fd);
            if libc::ftruncate(fd, length) != 0 {
                return Err(Fail::NoMemory);
            }
            while libc::fallocate(fd, 0, 0, length) != 0 {
                if io::Error::last_os_error().kind() != io::ErrorKind::Interrupted {
                    return Err(Fail::NoMemory);
                }
            }
            let at = libc::mmap(std::ptr::null_mut(), size as usize, libc::PROT_READ, libc::MAP_SHARED, fd, 0);
            if at == libc::MAP_FAILED {
                return Err(Fail::NoMemory);
            }
            Ok(Pool { number, at: at.cast(), size: size as usize, slots, slot_size: slot_size as usize, held: 0, is_retired: false, file: Some(file) })
        }
    }

    /// Before the first byte is read: the decoder has sealed the memory against a change of size, without
    /// which a read could end the app. A seal is not taken back.
    fn verify(&mut self) -> Result<(), Fail> {
        let Some(file) = &self.file else { return Ok(()) };
        // SAFETY: plain calls on a descriptor of ours.
        let (seals, length) = unsafe {
            let seals = libc::fcntl(file.as_raw_fd(), libc::F_GET_SEALS);
            let mut stat: libc::stat = std::mem::zeroed();
            let length = if libc::fstat(file.as_raw_fd(), &mut stat) == 0 { stat.st_size } else { -1 };
            (seals, length)
        };
        if seals < 0 || seals & libc::F_SEAL_SHRINK == 0 || seals & libc::F_SEAL_GROW == 0 {
            return Err(Fail::Broken("a pool that is not sealed"));
        }
        if usize::try_from(length) != Ok(self.size) {
            return Err(Fail::Broken("a pool of another size than was made"));
        }
        self.file = None;
        Ok(())
    }

    fn bytes(&self) -> &[u8] {
        // SAFETY: the whole mapping, which lives as long as the pool and cannot shrink once `verify` passed.
        // Only pixels are read from it: what the decoder writes into a held slot makes a wrong picture and
        // nothing else.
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
    /// A pool's descriptor, and where in `output` the message starts that it goes with.
    files: VecDeque<(usize, OwnedFd)>,
    pools: Vec<Pool>,
    /// `NeedPool`s since the last picture or seek.
    asks: u32,
    ready: VecDeque<Output>,
    /// Pictures from before a seek, to be released once all that was read with them was seen: a slot that
    /// comes twice is told then too.
    stale: Vec<Picture>,
    /// Packets sent and not yet taken.
    ahead: usize,
    number: u32,
    /// A flush whose answer has not come: all before it is dropped.
    awaited: Option<u32>,
    /// `Drain`s sent and not yet answered.
    drains: usize,
    /// A `Drain` went and neither a packet nor a flush since: another one is the same one, and has no
    /// answer of its own however late it comes.
    is_drain_asked: bool,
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
        let attempt = || {
            // A player that is being closed asks for nothing more.
            if wake.is_stopped.load(Ordering::SeqCst) {
                return Err(Fail::Woken);
            }
            let socket = UnixStream::connect(path).map_err(|e| match e.kind() {
                io::ErrorKind::NotFound | io::ErrorKind::ConnectionRefused | io::ErrorKind::PermissionDenied => Fail::Absent,
                _ => Fail::Closed,
            })?;
            Stream::over(socket, wake.clone(), codec, config, width, height)
        };
        match attempt() {
            // Once more, after a moment. Then it is as with no decoder at all.
            Err(Fail::Closed) => {
                if !wake.pause(AGAIN) {
                    return Err(Fail::Woken);
                }
                match attempt() {
                    Err(Fail::Closed) => Err(Fail::Absent),
                    other => other,
                }
            }
            other => other,
        }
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
            asks: 0,
            ready: VecDeque::new(),
            stale: Vec::new(),
            ahead: 0,
            number: 0,
            awaited: None,
            drains: 0,
            is_drain_asked: false,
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
            if let Some(Fail::Broken(_)) = self.failed {
                return Err(if self.input.is_empty() { Fail::Closed } else { Fail::Broken("half an answer") });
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
        self.is_drain_asked = false;
        Request::Packet { pts, data: data.to_vec() }.encode(&mut self.output);
        self.exchange(None)
    }

    /// No more packets for now: what is held back comes, and then [`Stream::is_drained`].
    pub fn drain(&mut self) -> Result<(), Fail> {
        // Several with no packet between them have one answer, so one is sent.
        if !self.is_drain_asked {
            self.is_drain_asked = true;
            self.drains += 1;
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
        self.is_drain_asked = false;
        self.asks = 0;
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
        // Only what is owed leaves here: the next wait tells what has gone wrong, and none of what has
        // come is lost.
        self.write();
        Ok(out)
    }

    fn release(&mut self, picture: &Picture) {
        if let Some(pool) = self.pools.iter_mut().find(|p| p.number == picture.pool) {
            pool.held &= !(1 << picture.slot);
            Request::Release { pool: picture.pool, slot: picture.slot }.encode(&mut self.output);
        }
        // A retired pool goes with its last picture.
        self.pools.retain(|p| !p.is_retired || p.held != 0);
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
        // An opening is ended by a stop only: a seek that comes during it must not leave the file with no
        // stream.
        let (event, is_open) = (if self.is_open { &self.wake.event } else { &self.wake.end }, self.is_open);
        let is_woken = |wake: &Wake| if is_open { wake.is_woken() } else { wake.is_stopped.load(Ordering::SeqCst) };
        let event = event.as_raw_fd();
        if is_woken(&self.wake) {
            return Err(Fail::Woken);
        }
        if let Some(Fail::Broken(why)) = self.failed {
            // All that came before the end is taken first.
            return if self.ready.is_empty() { Err(Fail::Broken(why)) } else { Ok(()) };
        }
        let writes = if self.output.is_empty() { 0 } else { libc::POLLOUT };
        let mut polled = [
            libc::pollfd { fd: self.socket.as_raw_fd(), events: libc::POLLIN | writes, revents: 0 },
            libc::pollfd { fd: event, events: libc::POLLIN, revents: 0 },
        ];
        let millis = wait.map_or(0, |w| w.as_millis().min(60_000) as i32);
        // SAFETY: two pollfds of our own.
        let count = unsafe { libc::poll(polled.as_mut_ptr(), 2, millis) };
        if is_woken(&self.wake) {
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
        while !self.output.is_empty() {
            // A descriptor goes with the first byte of its message, which is sent apart from what is before.
            let (count, file) = match self.files.front() {
                Some((0, file)) => (POOL_MESSAGE.min(self.output.len()), Some(file.as_raw_fd())),
                Some((at, _)) => (*at, None),
                None => (self.output.len(), None),
            };
            match send(&self.socket, &self.output[..count], file) {
                Ok(sent) if sent > 0 => {
                    if file.is_some() {
                        self.files.pop_front();
                    }
                    self.output.drain(..sent);
                    self.files.iter_mut().for_each(|(at, _)| *at = at.saturating_sub(sent));
                }
                Err(e) if e.kind() != io::ErrorKind::WouldBlock => {
                    // The reading side says why it ended.
                    self.output.clear();
                    self.files.clear();
                }
                _ => return,
            }
        }
    }

    /// One read. The decoder sends no descriptor; one that did come, the kernel closes unread.
    fn receive(&mut self) {
        let mut data = vec![0u8; 1 << 16];
        // SAFETY: a buffer of ours that lives through the call.
        let count = unsafe { libc::recv(self.socket.as_raw_fd(), data.as_mut_ptr().cast(), data.len(), 0) };
        let Ok(count) = usize::try_from(count) else {
            if io::Error::last_os_error().kind() != io::ErrorKind::WouldBlock {
                self.failed = Some(Fail::Broken("the connection failed"));
            }
            return;
        };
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
        // What answers the decoder leaves at once, whether or not the next wait comes soon.
        if result.is_ok() {
            self.write();
        }
        result
    }

    /// Makes the memory that the decoder asks for and queues it to be given, retiring what was before.
    /// All of a pool's making and keeping is here and in [`Pool`].
    fn give_pool(&mut self, number: u32, slots: u32, slot_size: u32) -> Result<(), Fail> {
        self.asks += 1;
        if self.asks > ASKS_MAX {
            return Err(Fail::Broken("memory asked for again and again"));
        }
        self.pools.iter_mut().for_each(|p| p.is_retired = true);
        self.pools.retain(|p| p.held != 0);
        if self.pools.iter().any(|p| p.number == number) {
            return Err(Fail::Broken("a pool's number twice"));
        }
        if self.pools.len() >= protocol::POOLS_MAX {
            return Err(Fail::Broken("too many pools"));
        }
        let pool = Pool::make(number, slots, slot_size)?;
        let file = pool.file.as_ref().expect("a new pool's").try_clone().map_err(|_| Fail::NoMemory)?;
        self.pools.push(pool);
        self.files.push_back((self.output.len(), file));
        Request::Pool { pool: number }.encode(&mut self.output);
        Ok(())
    }

    fn reply(&mut self, reply: Reply) -> Result<(), Fail> {
        let is_stale = self.awaited.is_some();
        match reply {
            Reply::Taken => self.ahead = self.ahead.checked_sub(1).ok_or(Fail::Broken("a packet taken that was not sent"))?,
            // Answered at any time, also before a seek's answer.
            Reply::NeedPool { pool, slots, slot_size } => self.give_pool(pool, slots, slot_size)?,
            Reply::Picture(picture) => {
                let pool = self.pools.iter_mut().find(|p| p.number == picture.pool).ok_or(Fail::Broken("a picture of no pool"))?;
                if pool.is_retired {
                    return Err(Fail::Broken("a picture in a retired pool"));
                }
                if picture.slot >= pool.slots || pool.held & (1 << picture.slot) != 0 {
                    return Err(Fail::Broken("a picture in a slot that is not free"));
                }
                pool.verify()?;
                places(&picture, pool.slot_size)?;
                pool.held |= 1 << picture.slot;
                self.asks = 0;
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

/// The bytes of a `Pool` message.
const POOL_MESSAGE: usize = 9;

/// One write of `bytes`, with a descriptor where there is one.
fn send(socket: &UnixStream, bytes: &[u8], file: Option<libc::c_int>) -> io::Result<usize> {
    let mut control = [0u64; 4];
    let mut part = libc::iovec { iov_base: bytes.as_ptr().cast_mut().cast(), iov_len: bytes.len() };
    // SAFETY: an all-zero msghdr is a valid empty one; its parts are ours and live through the call, and
    // the control buffer has room for one descriptor.
    let sent = unsafe {
        let mut message: libc::msghdr = std::mem::zeroed();
        message.msg_iov = &mut part;
        message.msg_iovlen = 1;
        if let Some(file) = file {
            let length = std::mem::size_of::<libc::c_int>() as u32;
            message.msg_control = control.as_mut_ptr().cast();
            message.msg_controllen = libc::CMSG_SPACE(length) as _;
            let head = libc::CMSG_FIRSTHDR(&message);
            (*head).cmsg_level = libc::SOL_SOCKET;
            (*head).cmsg_type = libc::SCM_RIGHTS;
            (*head).cmsg_len = libc::CMSG_LEN(length) as _;
            libc::CMSG_DATA(head).cast::<libc::c_int>().write_unaligned(file);
        }
        libc::sendmsg(socket.as_raw_fd(), &message, libc::MSG_NOSIGNAL)
    };
    usize::try_from(sent).map_err(|_| io::Error::last_os_error())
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

    const GRANTED: &[u8] = b"{\"parameters\":{\"version\":2}}\0";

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

    /// The client's `Pool` message and its descriptor.
    fn pool_of(socket: &UnixStream) -> (u32, OwnedFd) {
        let mut bytes = [0u8; 9];
        let mut control = [0u64; 4];
        let mut part = libc::iovec { iov_base: bytes.as_mut_ptr().cast(), iov_len: bytes.len() };
        // SAFETY: an all-zero msghdr is a valid empty one; the buffers live through the call, and a
        // descriptor that came is owned once.
        let (count, file) = unsafe {
            let mut message: libc::msghdr = std::mem::zeroed();
            message.msg_iov = &mut part;
            message.msg_iovlen = 1;
            message.msg_control = control.as_mut_ptr().cast();
            message.msg_controllen = std::mem::size_of_val(&control) as _;
            let count = libc::recvmsg(socket.as_raw_fd(), &mut message, libc::MSG_WAITALL);
            let head = libc::CMSG_FIRSTHDR(&message);
            assert!(!head.is_null() && (*head).cmsg_type == libc::SCM_RIGHTS, "no descriptor");
            (count, OwnedFd::from_raw_fd(libc::CMSG_DATA(head).cast::<libc::c_int>().read_unaligned()))
        };
        assert_eq!((count, &bytes[..5]), (9, &[5, 0, 0, 0, 5][..]));
        (u32::from_le_bytes(bytes[5..].try_into().unwrap()), file)
    }

    /// Seals as the decoder does, after it has cut the memory to `length` if one is given.
    fn seal(file: &OwnedFd, length: Option<i64>) {
        // SAFETY: plain calls on a descriptor that was given to us.
        unsafe {
            if let Some(length) = length {
                assert_eq!(libc::ftruncate(file.as_raw_fd(), length as libc::off_t), 0);
            }
            assert_eq!(libc::fcntl(file.as_raw_fd(), libc::F_ADD_SEALS, libc::F_SEAL_SHRINK | libc::F_SEAL_GROW), 0);
        }
    }

    /// A 16 by 16 picture of 8 bits in a slot of 4096 bytes.
    fn picture(pool: u32, slot: u32) -> Picture {
        let at = slot * 4096;
        Picture {
            pool, slot, pts: 0, width: 16, height: 16, crop: [0, 0, 16, 16], format: Format::I420, matrix: 2, range: 0, transfer: 2,
            primaries: 2, interlaced: 0, offsets: [at, at + 256, at + 320], strides: [16, 8, 8], sar_num: 0, sar_den: 0,
        }
    }

    fn need(pool: u32) -> Reply {
        Reply::NeedPool { pool, slots: 6, slot_size: 4096 }
    }

    /// What the stream ends with, after `stand_in` has had its say.
    fn ends_with(stand_in: impl FnOnce(&mut UnixStream) + Send + 'static) -> (Fail, usize) {
        let (done, wait) = std::sync::mpsc::channel::<()>();
        let (opened, thread) = with(move |mut socket| {
            grant(&mut socket);
            stand_in(&mut socket);
            let _ = wait.recv_timeout(Duration::from_secs(20));
        });
        let start = Instant::now();
        let mut stream = match opened {
            Ok(stream) => stream,
            // What it says came with the opening's answer, and ended the stream there.
            Err(fail) => {
                drop(done);
                thread.join().unwrap();
                return (fail, 0);
            }
        };
        let fail = loop {
            assert!(start.elapsed() < Duration::from_secs(5), "the stream goes on");
            // What has come is left unread, so that its slots stay held.
            if let Err(fail) = stream.exchange(Some(Duration::from_secs(2))) {
                break fail;
            }
        };
        drop(done);
        thread.join().unwrap();
        (fail, stream.pools.len())
    }

    #[test]
    fn a_pool_that_cannot_be_is_not_made() {
        for (slots, slot_size) in [(0, 4096), (7, 4096), (u32::MAX, u32::MAX), (6, 0), (6, (32 << 20) + 1), (6, u32::MAX), (u32::MAX, 4096)] {
            let got = ends_with(move |socket| say(socket, &[Reply::NeedPool { pool: 1, slots, slot_size }]));
            assert_eq!(got, (Fail::Broken("a pool of a size that cannot be"), 0), "{slots} of {slot_size}");
        }
    }

    #[test]
    fn memory_asked_for_again_and_again_ends_the_stream() {
        let got = ends_with(|socket| {
            for number in 1..=3 {
                say(socket, &[need(number)]);
                assert_eq!(pool_of(socket).0, number);
            }
            say(socket, &[need(4)]);
        });
        assert_eq!(got, (Fail::Broken("memory asked for again and again"), 1));
    }

    #[test]
    fn three_pools_at_the_most_are_held() {
        let got = ends_with(|socket| {
            for number in 1..=3 {
                say(socket, &[need(number)]);
                seal(&pool_of(socket).1, None);
                say(socket, &[Reply::Picture(picture(number, 0))]);
            }
            say(socket, &[need(4)]);
        });
        assert_eq!(got, (Fail::Broken("too many pools"), 3));
    }

    #[test]
    fn a_pool_is_seen_sealed_and_whole_before_it_is_read() {
        for (length, is_sealed, why) in [(None, false, "a pool that is not sealed"), (Some(4096), true, "a pool of another size than was made")] {
            let got = ends_with(move |socket| {
                say(socket, &[need(1)]);
                let file = pool_of(socket).1;
                if is_sealed {
                    seal(&file, length);
                }
                say(socket, &[Reply::Picture(picture(1, 0))]);
            });
            assert_eq!(got.0, Fail::Broken(why));
        }
    }

    #[test]
    fn a_retired_pool_takes_no_picture_and_no_number_is_held_twice() {
        for (again, why) in [(Reply::Picture(picture(1, 1)), "a picture in a retired pool"), (need(1), "a pool's number twice")] {
            let got = ends_with(move |socket| {
                say(socket, &[need(1)]);
                seal(&pool_of(socket).1, None);
                say(socket, &[Reply::Picture(picture(1, 0)), need(2)]);
                pool_of(socket);
                say(socket, &[again]);
            });
            assert_eq!(got.0, Fail::Broken(why));
        }
    }

    #[test]
    fn a_picture_that_names_what_lies_outside_its_slot_is_refused() {
        let bad: [fn(&mut Picture); 6] = [
            |p| p.offsets = [u32::MAX; 3],
            |p| p.strides = [u32::MAX; 3],
            |p| p.offsets[2] = 6 * 4096 - 8,
            |p| (p.width, p.height) = (u32::MAX, u32::MAX),
            |p| p.width = 0,
            |p| p.slot = 6,
        ];
        for change in bad {
            let mut wrong = picture(1, 0);
            change(&mut wrong);
            let got = ends_with(move |socket| {
                say(socket, &[need(1)]);
                seal(&pool_of(socket).1, None);
                say(socket, &[Reply::Picture(wrong)]);
            });
            assert!(matches!(got.0, Fail::Broken(why) if why.starts_with("a picture")), "{wrong:?} {got:?}");
        }
    }

    #[test]
    fn memory_asked_for_during_a_seek_is_given() {
        let (opened, thread) = with(|mut socket| {
            let mut input = grant(&mut socket);
            assert_eq!(hear(&mut socket, &mut input, 1), [Request::Flush { number: 1 }]);
            say(&mut socket, &[need(9)]);
            assert_eq!(pool_of(&socket).0, 9);
            say(&mut socket, &[Reply::Flushed { number: 1 }, Reply::Drained]);
        });
        let mut stream = opened.unwrap();
        stream.flush().unwrap();
        while stream.awaited.is_some() {
            stream.wait().unwrap();
        }
        thread.join().unwrap();
    }

    #[test]
    fn a_drain_at_the_start_is_answered_and_is_one() {
        let (go, wait) = std::sync::mpsc::channel::<()>();
        let (opened, thread) = with(move |mut socket| {
            let mut input = grant(&mut socket);
            assert_eq!(hear(&mut socket, &mut input, 1), [Request::Drain]);
            say(&mut socket, &[Reply::Drained]);
            let _ = wait.recv();
        });
        let mut stream = opened.unwrap();
        stream.drain().unwrap();
        while !stream.is_drained() {
            stream.wait().unwrap();
        }
        // The same one again, long after: no answer of its own is to be waited for.
        stream.drain().unwrap();
        assert!(stream.is_drained());
        drop(go);
        thread.join().unwrap();
    }

    #[test]
    fn pictures_held_when_the_decoder_goes_are_still_read() {
        let (opened, thread) = with(|mut socket| {
            grant(&mut socket);
            say(&mut socket, &[need(1)]);
            seal(&pool_of(&socket).1, None);
            let pictures: Vec<Reply> = (0..6).map(|slot| Reply::Picture(picture(1, slot))).collect();
            say(&mut socket, &pictures);
        });
        let mut stream = opened.unwrap();
        while stream.ready.len() < 6 {
            stream.exchange(Some(Duration::from_secs(2))).unwrap();
        }
        // It has gone, and that it has gone is read while every picture is still held.
        thread.join().unwrap();
        while stream.failed.is_none() {
            stream.exchange(Some(Duration::from_secs(2))).unwrap();
        }
        let mut read = 0;
        while let Some(output) = stream.take() {
            let Output::Picture(p) = output else { panic!("sound") };
            stream.read(&p, |planes| assert_eq!(planes.data.map(<[u8]>::len), [256, 64, 64])).unwrap();
            read += 1;
        }
        assert_eq!(read, 6);
        let start = Instant::now();
        let fail = loop {
            assert!(start.elapsed() < Duration::from_secs(2), "the end of the stream was not seen");
            if let Err(fail) = stream.wait() {
                break fail;
            }
        };
        assert!(matches!(fail, Fail::Broken(_)), "{fail:?}");
    }

    #[test]
    fn a_retired_pool_goes_with_its_last_picture() {
        let (go, wait) = std::sync::mpsc::channel::<()>();
        let (opened, thread) = with(move |mut socket| {
            grant(&mut socket);
            say(&mut socket, &[need(1)]);
            seal(&pool_of(&socket).1, None);
            say(&mut socket, &[Reply::Picture(picture(1, 0)), need(2)]);
            pool_of(&socket);
            let _ = wait.recv();
        });
        let mut stream = opened.unwrap();
        while stream.pools.len() < 2 {
            stream.exchange(Some(Duration::from_secs(2))).unwrap();
        }
        let Some(Output::Picture(held)) = stream.take() else { panic!("no picture") };
        stream.read(&held, |_| {}).unwrap();
        assert_eq!(stream.pools.iter().map(|p| p.number).collect::<Vec<_>>(), [2]);
        drop(go);
        thread.join().unwrap();
    }

    /// A socket where the first `closed` connections are dropped unanswered and the rest are granted. The
    /// count is of the connections made.
    fn closing(name: &str, closed: usize) -> (std::path::PathBuf, Arc<std::sync::atomic::AtomicUsize>) {
        let path = std::env::temp_dir().join(format!("kit-video-{}-{name}", std::process::id()));
        let _ = std::fs::remove_file(&path);
        let listener = std::os::unix::net::UnixListener::bind(&path).unwrap();
        let made = Arc::new(std::sync::atomic::AtomicUsize::new(0));
        let count = made.clone();
        std::thread::spawn(move || {
            for mut socket in listener.incoming().flatten() {
                if count.fetch_add(1, Ordering::SeqCst) >= closed {
                    grant(&mut socket);
                }
            }
        });
        (path, made)
    }

    #[test]
    fn closed_with_no_answer_is_tried_once_more() {
        let (path, made) = closing("once", 1);
        let wake = Wake::new().unwrap();
        // A seek that comes during the opening does not end it.
        wake.flushing(true);
        let start = Instant::now();
        let opened = Stream::open(&path, wake, "h264", &[1], 64, 64);
        assert!(opened.is_ok(), "{:?}", opened.err());
        assert_eq!(made.load(Ordering::SeqCst), 2);
        assert!(start.elapsed() >= Duration::from_millis(500));
    }

    #[test]
    fn closed_twice_is_no_decoder() {
        let (path, made) = closing("twice", usize::MAX);
        let opened = Stream::open(&path, Wake::new().unwrap(), "h264", &[1], 64, 64);
        assert_eq!(opened.err(), Some(Fail::Absent));
        std::thread::sleep(Duration::from_millis(700));
        assert_eq!(made.load(Ordering::SeqCst), 2);
    }

    #[test]
    fn a_stop_ends_the_pause_at_once() {
        let (path, made) = closing("stop", usize::MAX);
        let wake = Wake::new().unwrap();
        let stopper = wake.clone();
        let thread = std::thread::spawn(move || {
            std::thread::sleep(Duration::from_millis(100));
            stopper.stop();
        });
        let start = Instant::now();
        let opened = Stream::open(&path, wake, "h264", &[1], 64, 64);
        let took = start.elapsed();
        assert_eq!(opened.err(), Some(Fail::Woken));
        assert!(took < Duration::from_millis(400), "{took:?}");
        std::thread::sleep(Duration::from_millis(700));
        assert_eq!(made.load(Ordering::SeqCst), 1);
        thread.join().unwrap();
    }
}
