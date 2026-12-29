//! H.264, H.265 and AAC through the system's decoder (src/system.rs, src/service.rs): play, pause, seek,
//! the end, and a decoder that misbehaves. It needs GStreamer and no window, sound device or decoder:
//! a stand-in serves the protocol (the same file as ours), and says which picture is which by the
//! packets' times. The clips of tests/data are black pictures and silence, 10 s at 25 a second.
//!
//! With `KIT_MEDIA_SERVICE` (the base's program, os/services/media) and `KIT_FFMPEG` (with libx264 and
//! libx265) it plays numbered clips through the real decoder instead. One line a check, `ok` or `FAIL`.
#![cfg_attr(not(target_os = "linux"), allow(unused))]

#[cfg(not(target_os = "linux"))]
fn main() {}

#[cfg(target_os = "linux")]
fn main() {
    linux::main();
}

#[cfg(target_os = "linux")]
#[allow(dead_code, clippy::all)]
#[path = "../../../../os/services/media/protocol/src/lib.rs"]
mod protocol;

#[cfg(target_os = "linux")]
mod linux {
    use std::collections::VecDeque;
    use std::fs::File;
    use std::io::Write;
    use std::os::fd::{AsRawFd, FromRawFd, OwnedFd};
    use std::os::unix::net::{UnixListener, UnixStream};
    use std::path::{Path, PathBuf};
    use std::process::Command;
    use std::sync::atomic::{AtomicUsize, Ordering};
    use std::sync::{Arc, Mutex};
    use std::thread::sleep;
    use std::time::{Duration, Instant};

    use kit_core::surface::{Caret, Cursor, Form, Frame, FrameHandle, Layer, Lent, Matrix, SurfaceHold};
    use kit_video::{Player, State};

    use super::protocol;
    use super::protocol::{Format, Picture, Reason, Reply, Request};

    const FPS: usize = 25;
    const RATE: usize = 48000;
    const FRAMES: usize = 250;
    const EVERY: usize = 10;
    const WIDTH: usize = 320;
    const HEIGHT: usize = 64;
    /// The height after a change of size.
    const TALL: usize = 96;
    /// The pictures that the stand-in holds back, as a decoder with threads does.
    const HELD: usize = 3;
    /// An AAC encoder's lead-in, in samples, which the clips' own times leave before their beginning.
    const LEAD: f64 = 1024.0 / RATE as f64;

    static FAILED: AtomicUsize = AtomicUsize::new(0);
    static PASSED: AtomicUsize = AtomicUsize::new(0);

    fn check(is_ok: bool, what: impl AsRef<str>) {
        if is_ok { &PASSED } else { &FAILED }.fetch_add(1, Ordering::SeqCst);
        println!("{}{}", if is_ok { "ok    system: " } else { "FAIL  system: " }, what.as_ref());
    }

    // ---- The stand-in.

    /// How the stand-in treats a stream of pictures.
    #[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
    enum Mode {
        #[default]
        Good,
        TenBits,
        Busy,
        /// Busy before the call is read, and the connection closes.
        BusyUnread,
        /// Never a `Taken`, and the connection ends at the sixteenth packet.
        ClosesOwing,
        /// The connection ends after some pictures.
        Closes,
        Unsealed,
        PastThePool,
        SlotNotFree,
        /// After a flush, old pictures come first, and `Flushed` late.
        LateFlushed,
        Nonsense,
        Unsupported,
        /// Takes nothing and says nothing.
        Silent,
        /// Asks for new memory at a seek, and says `Flushed` only once it has it.
        AsksAtSeek,
        /// The pictures' size changes after some of them, in the middle.
        Resizes,
        /// Asks for memory again and again, and gives no picture.
        AsksForever,
        /// Goes away as soon as it has filled every slot.
        ClosesHolding,
    }

    #[derive(Default)]
    struct Stand {
        mode: Mutex<Mode>,
        /// Streams open now, and opened ever, of pictures and of sound.
        live: AtomicUsize,
        pictures: AtomicUsize,
        sounds: AtomicUsize,
        /// What a client did against the protocol.
        wrongs: Mutex<Vec<String>>,
        /// The shape of a pixel that the pictures say.
        shape: Mutex<(u32, u32)>,
        /// Memory that a client gave.
        given_pools: AtomicUsize,
        /// Connections still to be closed with no answer, and those closed so.
        to_close: AtomicUsize,
        closed: AtomicUsize,
    }

    fn serve(stand: Arc<Stand>, listener: UnixListener, real: Option<PathBuf>) {
        std::thread::spawn(move || {
            for socket in listener.incoming().flatten() {
                let stand = stand.clone();
                if let Some(program) = &real {
                    let mut child = Command::new(program).stdin(OwnedFd::from(socket)).spawn().expect("rouge-media");
                    std::thread::spawn(move || child.wait());
                    continue;
                }
                // Only this thread takes from the count.
                if stand.to_close.load(Ordering::SeqCst) > 0 {
                    stand.to_close.fetch_sub(1, Ordering::SeqCst);
                    stand.closed.fetch_add(1, Ordering::SeqCst);
                    continue;
                }
                std::thread::spawn(move || {
                    stand.live.fetch_add(1, Ordering::SeqCst);
                    Connection::new(stand.clone(), socket).run();
                    stand.live.fetch_sub(1, Ordering::SeqCst);
                });
            }
        });
    }

    /// Memory that the client gave, mapped to write.
    struct Shared {
        number: u32,
        at: *mut u8,
        size: usize,
        slot_size: usize,
        held: [bool; protocol::POOL_SLOTS as usize],
    }

    impl Drop for Shared {
        fn drop(&mut self) {
            // SAFETY: the mapping of `take_pool`, undone once.
            unsafe { libc::munmap(self.at.cast(), self.size) };
        }
    }

    /// `memfd_create` with `MFD_NOEXEC_SEAL` sets this seal, and a client sets none.
    const SEAL_EXEC: libc::c_int = 0x20;

    struct Connection {
        stand: Arc<Stand>,
        socket: UnixStream,
        input: Vec<u8>,
        /// Descriptors that have come and whose message has not been read.
        files: VecDeque<OwnedFd>,
        mode: Mode,
        is_video: bool,
        /// The pool that pictures go into, and those before it of which a slot is still held.
        current: Option<Shared>,
        retired: Vec<Shared>,
        /// The pool asked for and not yet given, and the size of its slots.
        asked: Option<(u32, usize)>,
        next_pool: u32,
        waiting: VecDeque<i64>,
        /// Pictures written together, for a decoder that goes with all of them held.
        batch: Vec<u8>,
        given: usize,
        flushes: usize,
    }

    impl Connection {
        fn new(stand: Arc<Stand>, socket: UnixStream) -> Connection {
            let mode = *stand.mode.lock().unwrap();
            Connection { stand, socket, input: Vec::new(), files: VecDeque::new(), mode, is_video: false, current: None, retired: Vec::new(), asked: None, next_pool: 1, waiting: VecDeque::new(), batch: Vec::new(), given: 0, flushes: 0 }
        }

        fn wrong(&self, what: impl Into<String>) {
            self.stand.wrongs.lock().unwrap().push(what.into());
        }

        /// One read, with any descriptor that comes.
        fn fill(&mut self) -> bool {
            let mut part = [0u8; 1 << 16];
            let mut control = [0u64; 8];
            let mut into = libc::iovec { iov_base: part.as_mut_ptr().cast(), iov_len: part.len() };
            // SAFETY: an all-zero msghdr is a valid empty one; its buffers live through the call, and a
            // descriptor that came is owned once.
            let count = unsafe {
                let mut message: libc::msghdr = std::mem::zeroed();
                message.msg_iov = &mut into;
                message.msg_iovlen = 1;
                message.msg_control = control.as_mut_ptr().cast();
                message.msg_controllen = std::mem::size_of_val(&control) as _;
                let count = libc::recvmsg(self.socket.as_raw_fd(), &mut message, libc::MSG_CMSG_CLOEXEC);
                if count > 0 {
                    let mut head = libc::CMSG_FIRSTHDR(&message);
                    while !head.is_null() {
                        if (*head).cmsg_type == libc::SCM_RIGHTS {
                            let bytes = (*head).cmsg_len as usize - libc::CMSG_LEN(0) as usize;
                            for i in 0..bytes / 4 {
                                let fd = libc::CMSG_DATA(head).cast::<libc::c_int>().add(i).read_unaligned();
                                self.files.push_back(OwnedFd::from_raw_fd(fd));
                            }
                        }
                        head = libc::CMSG_NXTHDR(&message, head);
                    }
                }
                count
            };
            if count <= 0 {
                return false;
            }
            self.input.extend_from_slice(&part[..count as usize]);
            true
        }

        fn send(&mut self, reply: &Reply) -> bool {
            let mut bytes = Vec::new();
            reply.encode(&mut bytes);
            self.socket.write_all(&bytes).is_ok()
        }

        fn run(&mut self) {
            if self.mode == Mode::BusyUnread {
                // Whether it is of pictures is not known yet: the first of the player's is taken so.
                let _ = self.socket.write_all(b"{\"error\":\"com.rougeos.Media.Busy\",\"parameters\":{}}\0");
                return;
            }
            let end = loop {
                if let Some(end) = self.input.iter().position(|b| *b == 0) {
                    break end;
                }
                if !self.fill() {
                    return;
                }
            };
            let call: serde_json::Value = serde_json::from_slice(&self.input[..end]).unwrap_or_default();
            self.input.drain(..=end);
            if call["method"] != "com.rougeos.Media.Open" || call["upgrade"] != true {
                self.stand.wrongs.lock().unwrap().push(format!("a call that is not Open: {call}"));
                return;
            }
            self.is_video = call["parameters"]["codec"] != "aac";
            if call["parameters"]["config"].as_str().is_none_or(str::is_empty) {
                self.stand.wrongs.lock().unwrap().push("no codec data".to_string());
            }
            if self.is_video { &self.stand.pictures } else { &self.stand.sounds }.fetch_add(1, Ordering::SeqCst);
            if !self.is_video {
                self.mode = Mode::Good;
            }
            if call["parameters"]["version"] != 2 {
                self.wrong(format!("a version that is not 2: {call}"));
            }
            let answer: &[u8] = match self.mode {
                Mode::Busy => b"{\"error\":\"com.rougeos.Media.Busy\",\"parameters\":{}}\0",
                _ => b"{\"parameters\":{\"version\":2}}\0",
            };
            if self.socket.write_all(answer).is_err() || self.mode == Mode::Busy {
                return;
            }
            if self.mode == Mode::Silent {
                while self.fill() {
                    self.input.clear();
                }
                return;
            }
            loop {
                while let Ok(Some((kind, body, size))) = protocol::frame(&self.input, protocol::REQUEST_MAX) {
                    let request = Request::decode(kind, body);
                    self.input.drain(..size);
                    let Ok(request) = request else {
                        self.stand.wrongs.lock().unwrap().push("a message that is not one".to_string());
                        return;
                    };
                    if !self.act(request) {
                        return;
                    }
                }
                if !self.fill() {
                    return;
                }
            }
        }

        fn act(&mut self, request: Request) -> bool {
            match request {
                Request::Packet { pts, .. } => {
                    if self.mode == Mode::ClosesOwing {
                        self.given += 1;
                        return self.given < protocol::PACKETS_AHEAD;
                    }
                    if !self.send(&Reply::Taken) {
                        return false;
                    }
                    if !self.is_video {
                        return self.sound(pts);
                    }
                    match self.mode {
                        Mode::Unsupported => return self.send(&Reply::Unsupported { reason: Reason::Profile }),
                        Mode::Nonsense => {
                            let _ = self.socket.write_all(&[9, 0, 0, 0, 200, 1, 2, 3, 4, 5, 6, 7, 8]);
                            return true;
                        }
                        Mode::Closes if self.given >= 20 => return false,
                        _ => {}
                    }
                    self.waiting.push_back(pts);
                    while self.waiting.len() > HELD {
                        let pts = self.waiting.pop_front().unwrap();
                        if !self.picture(pts) {
                            return false;
                        }
                    }
                    true
                }
                Request::Release { pool, slot } => {
                    let shared = self.current.iter_mut().chain(&mut self.retired).find(|p| p.number == pool);
                    match shared.and_then(|p| p.held.get_mut(slot as usize)).filter(|held| **held) {
                        Some(held) => *held = false,
                        None => self.wrong(format!("a release of pool {pool} slot {slot}, not held")),
                    }
                    self.retired.retain(|p| p.held.contains(&true));
                    true
                }
                Request::Pool { pool } => self.take_pool(pool),
                Request::Drain => {
                    while let Some(pts) = self.waiting.pop_front() {
                        if !self.picture(pts) {
                            return false;
                        }
                    }
                    self.send(&Reply::Drained)
                }
                Request::Flush { number } => {
                    self.waiting.clear();
                    self.flushes += 1;
                    if self.mode == Mode::AsksAtSeek && self.is_video && self.current.is_some() {
                        let size = self.current.as_ref().map_or(0, |p| p.slot_size);
                        let _ = self.socket.set_read_timeout(Some(Duration::from_secs(3)));
                        if !self.ask(size) {
                            self.wrong("no memory for a NeedPool that came before Flushed");
                            return false;
                        }
                        let _ = self.socket.set_read_timeout(None);
                    }
                    if self.mode == Mode::LateFlushed && self.is_video {
                        // An earlier seek's answer, and pictures of before this one.
                        if !self.send(&Reply::Flushed { number: number.wrapping_sub(1) }) {
                            return false;
                        }
                        for _ in 0..12 {
                            if !self.picture(255 * 40_000_000) {
                                return false;
                            }
                        }
                        sleep(Duration::from_millis(100));
                    }
                    self.send(&Reply::Flushed { number })
                }
            }
        }

        /// Heeds what has come until `is_done`: releases, a flush and the memory asked for. Like a decoder it
        /// reads all that has come, so none of these waits behind packets.
        fn pump(&mut self, is_done: impl Fn(&Connection) -> bool) -> bool {
            while !is_done(self) {
                let mut at = 0;
                let mut is_news = false;
                while let Ok(Some((kind, body, size))) = protocol::frame(&self.input[at..], protocol::REQUEST_MAX) {
                    let Ok(request) = Request::decode(kind, body) else { return false };
                    if !matches!(request, Request::Release { .. } | Request::Flush { .. } | Request::Pool { .. }) {
                        at += size;
                        continue;
                    }
                    self.input.drain(at..at + size);
                    // What waited before a seek is taken and gone.
                    if matches!(request, Request::Flush { .. }) {
                        while at > 0 {
                            let Ok(Some((kind, _, size))) = protocol::frame(&self.input[..at], protocol::REQUEST_MAX) else { return false };
                            self.input.drain(..size);
                            at -= size;
                            if kind == 1 && !self.send(&Reply::Taken) {
                                return false;
                            }
                        }
                    }
                    is_news = true;
                    if !self.act(request) {
                        return false;
                    }
                    break;
                }
                if !is_news && !self.fill() {
                    return false;
                }
            }
            true
        }

        /// Asks the client for memory and waits for it. The pool before is retired.
        fn ask(&mut self, slot_size: usize) -> bool {
            let number = self.next_pool;
            self.next_pool += 1;
            self.retired.extend(self.current.take().filter(|p| p.held.contains(&true)));
            self.asked = Some((number, slot_size));
            self.send(&Reply::NeedPool { pool: number, slots: protocol::POOL_SLOTS, slot_size: slot_size as u32 }) && self.pump(|c| c.asked.is_none())
        }

        /// The memory of a `Pool` message, held to what the protocol asks of it.
        fn take_pool(&mut self, number: u32) -> bool {
            let (Some((asked, slot_size)), Some(file)) = (self.asked.take(), self.files.pop_front()) else {
                self.wrong("a Pool that was not asked for, or with no descriptor");
                return false;
            };
            let size = slot_size * protocol::POOL_SLOTS as usize;
            let link = std::fs::read_link(format!("/proc/self/fd/{}", file.as_raw_fd())).unwrap_or_default();
            // SAFETY: plain calls on a descriptor of ours, then a new mapping of it.
            let (seals, length, blocks, at) = unsafe {
                let seals = libc::fcntl(file.as_raw_fd(), libc::F_GET_SEALS);
                let mut stat: libc::stat = std::mem::zeroed();
                libc::fstat(file.as_raw_fd(), &mut stat);
                let at = libc::mmap(std::ptr::null_mut(), size, libc::PROT_READ | libc::PROT_WRITE, libc::MAP_SHARED, file.as_raw_fd(), 0);
                (seals, stat.st_size as usize, stat.st_blocks as usize, at)
            };
            if asked != number || !self.files.is_empty() || !link.to_string_lossy().starts_with("/memfd:") || seals != SEAL_EXEC || length != size || blocks * 512 < size || at == libc::MAP_FAILED {
                self.wrong(format!("pool {number} of {asked}: {link:?}, seals {seals:#x}, {length} of {size} bytes, {blocks} blocks, {} more descriptors", self.files.len()));
                return false;
            }
            if self.mode != Mode::Unsealed {
                // SAFETY: seals on the descriptor that was given for this.
                unsafe { libc::fcntl(file.as_raw_fd(), libc::F_ADD_SEALS, libc::F_SEAL_SHRINK | libc::F_SEAL_GROW | libc::F_SEAL_FUTURE_WRITE) };
            }
            self.stand.given_pools.fetch_add(1, Ordering::SeqCst);
            self.current = Some(Shared { number, at: at.cast(), size, slot_size, held: Default::default() });
            true
        }

        /// The picture of `pts`: its number in eight blocks of black and white across the luma, and one
        /// colour all over.
        fn picture(&mut self, pts: i64) -> bool {
            let is_ten = self.mode == Mode::TenBits;
            let sample = if is_ten { 2 } else { 1 };
            let height = if self.mode == Mode::Resizes && self.given >= 30 { TALL } else { HEIGHT };
            let slot_size = (WIDTH * height * sample * 3 / 2).next_multiple_of(4096);
            let before = self.flushes;
            if self.current.as_ref().is_none_or(|p| p.slot_size != slot_size) && !self.ask(slot_size) {
                return false;
            }
            if self.mode == Mode::AsksForever {
                while self.ask(slot_size) {}
                return false;
            }
            if !self.pump(|c| c.current.as_ref().is_some_and(|p| p.held.contains(&false))) {
                return false;
            }
            // A seek that came while this one waited: it is gone.
            if self.flushes != before {
                return true;
            }
            let number = ((pts as f64 / 1e9 * FPS as f64).round() as usize) & 255;
            let (black, white, blue, red): (u16, u16, u16, u16) = if is_ten { (64, 940, 400, 600) } else { (16, 235, 100, 150) };
            let row: Vec<u8> = (0..WIDTH)
                .flat_map(|x| {
                    let value = if number >> (x * 8 / WIDTH) & 1 == 1 { white } else { black };
                    value.to_le_bytes().into_iter().take(sample)
                })
                .collect();
            let chroma = |value: u16| value.to_le_bytes().into_iter().take(sample).collect::<Vec<u8>>().repeat(WIDTH / 2 * height / 2);
            let data = [row.repeat(height), chroma(blue), chroma(red)];
            let strides = [WIDTH * sample, WIDTH / 2 * sample, WIDTH / 2 * sample];
            let (sar_num, sar_den) = *self.stand.shape.lock().unwrap();
            let Some(shared) = &mut self.current else { return false };
            let Some(slot) = shared.held.iter().position(|held| !held) else { return false };
            let mut offsets = [0u32; 3];
            let mut offset = slot * shared.slot_size;
            for (plane, bytes) in data.iter().enumerate() {
                offsets[plane] = offset as u32;
                // SAFETY: inside the slot, which was sized for these three planes.
                unsafe { std::ptr::copy_nonoverlapping(bytes.as_ptr(), shared.at.add(offset), bytes.len()) };
                offset += bytes.len();
            }
            if self.mode == Mode::PastThePool && self.given >= 5 {
                offsets[2] = shared.size as u32 - 16;
            }
            shared.held[slot] = true;
            self.given += 1;
            let picture = Picture {
                pool: shared.number,
                slot: slot as u32,
                pts,
                width: WIDTH as u32,
                height: height as u32,
                crop: [0, 0, WIDTH as u32, height as u32],
                format: if is_ten { Format::I420x10 } else { Format::I420 },
                matrix: if is_ten { 9 } else { 2 },
                range: if is_ten { 2 } else { 0 },
                transfer: 2,
                primaries: 2,
                interlaced: 0,
                offsets,
                strides: strides.map(|s| s as u32),
                sar_num,
                sar_den,
            };
            let mut message = Vec::new();
            Reply::Picture(picture).encode(&mut message);
            if self.mode == Mode::SlotNotFree && self.given == 5 {
                // The same slot again in the same write, before any release can come.
                message.extend_from_within(..);
            }
            if self.mode == Mode::ClosesHolding {
                self.batch.extend_from_slice(&message);
                if !self.given.is_multiple_of(protocol::POOL_SLOTS as usize) {
                    return true;
                }
                let _ = self.socket.write_all(&self.batch);
                return false;
            }
            self.socket.write_all(&message).is_ok()
        }

        /// The sound of a packet at `pts`: silence, with a click where the clip's own time, after the
        /// lead-in, comes to every tenth picture.
        fn sound(&mut self, pts: i64) -> bool {
            let start = pts as f64 / 1e9;
            let samples: Vec<u8> = (0..1024)
                .flat_map(|i| {
                    let at = start + f64::from(i) / RATE as f64 - LEAD;
                    let since = at.rem_euclid(EVERY as f64 / FPS as f64);
                    let is_click = at > -0.0005 && since < 0.002;
                    (if is_click { if i / 12 % 2 == 0 { 0.9f32 } else { -0.9 } } else { 0.0 }).to_le_bytes()
                })
                .collect();
            self.send(&Reply::Sound { pts, rate: RATE as u32, channels: 1, layout: 4, samples })
        }
    }

    // ---- What the player does.

    /// A picture's number, its form, and its first pair of chroma.
    type Seen1 = (Instant, usize);

    #[derive(Default)]
    struct Seen {
        pictures: Vec<Seen1>,
        clicks: Vec<Instant>,
        states: Vec<State>,
        last: Option<(Form, u8, u8, u8, u8)>,
    }

    #[derive(Clone, Default)]
    struct Screen(Arc<Mutex<Seen>>);

    impl SurfaceHold for Screen {
        fn present(&self, _layer: Layer, frame: Frame<'_>, _lent: Option<Lent>) {
            let now = Instant::now();
            let FrameHandle::Nv12 { luma, luma_stride, chroma, .. } = frame.handle else { return };
            let row = &luma[luma_stride as usize * (frame.height as usize / 2)..];
            let width = frame.width as usize;
            let number = (0..8).filter(|bit| row[bit * width / 8 + width / 16] > 128).map(|bit| 1 << bit).sum();
            let low = row[..width].iter().copied().min().unwrap_or(0);
            let high = row[..width].iter().copied().max().unwrap_or(0);
            let mut seen = self.0.lock().unwrap();
            seen.last = Some((frame.form, low, high, chroma[0], chroma[1]));
            seen.pictures.push((now, number));
        }
        fn popup(&self, _rect: Option<[f32; 4]>) {}
        fn cursor(&self, _cursor: Cursor) {}
        fn focus_next(&self, _forward: bool) {}
        fn caret(&self, _caret: Option<Caret>) {}
        fn clear(&self) {}
        fn stop(&self) {}
        fn end(&self) {}
    }

    impl Screen {
        fn open(&self, path: &Path) -> Player {
            let (states, sounds) = (self.0.clone(), self.0.clone());
            let last = Mutex::new(None::<Instant>);
            let heard = move |samples: &[f32], rate: u32| {
                let now = Instant::now();
                let mut last = last.lock().unwrap();
                for (i, sample) in samples.iter().enumerate() {
                    let at = now + Duration::from_secs_f64(i as f64 / f64::from(rate));
                    if sample.abs() > 0.3 && last.is_none_or(|last| at.saturating_duration_since(last) > Duration::from_millis(100)) {
                        *last = Some(at);
                        sounds.lock().unwrap().clicks.push(at);
                    }
                }
            };
            let file = File::open(path).expect("a clip");
            Player::open_heard(file, Arc::new(self.clone()), move |state| states.lock().unwrap().states.push(state), Box::new(heard)).expect("GStreamer")
        }

        fn count(&self) -> usize {
            self.0.lock().unwrap().pictures.len()
        }

        fn since(&self, from: usize) -> Vec<usize> {
            let mut numbers: Vec<usize> = self.0.lock().unwrap().pictures[from..].iter().map(|p| p.1).collect();
            numbers.dedup();
            numbers
        }

        fn state(&self) -> State {
            self.0.lock().unwrap().states.last().copied().unwrap_or(State::Opening)
        }

        fn wait(&self, state: State) -> bool {
            let start = Instant::now();
            while self.state() != state && start.elapsed() < Duration::from_secs(20) {
                sleep(Duration::from_millis(5));
            }
            self.state() == state
        }

        /// Each click that fell due since `from` against the clicked picture nearest to it.
        fn sync(&self, from: Instant, to: Instant, what: &str) {
            let seen = self.0.lock().unwrap();
            let millis = |a: Instant, b: Instant| if a >= b { (a - b).as_secs_f64() * 1e3 } else { -(b - a).as_secs_f64() * 1e3 };
            let clicked = |at: &Instant| {
                let pictures = seen.pictures.iter().filter(|p| p.1 % EVERY == 0 && p.0 >= from && p.0 <= to);
                pictures.map(|p| millis(*at, p.0)).min_by(|a, b| a.abs().total_cmp(&b.abs()))
            };
            let margin = Duration::from_millis(250);
            let apart: Vec<f64> = seen.clicks.iter().filter(|at| **at >= from + margin && **at + margin <= to).filter_map(clicked).collect();
            let low = apart.iter().copied().fold(0.0, f64::min);
            let high = apart.iter().copied().fold(0.0, f64::max);
            let half = 500.0 / FPS as f64;
            check(apart.len() >= 3 && low >= -half && high <= half, format!("{what}: {} clicks within half a picture of theirs ({low:.1} to {high:.1} ms)", apart.len()));
        }
    }

    fn is_open(path: &Path) -> bool {
        let links = std::fs::read_dir("/proc/self/fd").expect("descriptors");
        links.flatten().any(|entry| std::fs::read_link(entry.path()).is_ok_and(|to| to == path))
    }

    /// Play, pause, seek (also while paused), the end and closing, on a clip of numbered pictures.
    fn plays(path: &Path, name: &str) {
        let screen = Screen::default();
        let player = screen.open(path);
        check(screen.wait(State::Ready), format!("{name}: ready ({:?})", screen.state()));
        sleep(Duration::from_millis(300));
        check(screen.since(0) == [0], format!("{name}: opened paused on the first picture ({:?})", screen.since(0)));
        check(player.way().decoder == "system", format!("{name}: by the system's decoder ({:?})", player.way()));
        let duration = player.duration().unwrap_or(0.0);
        check((duration - 10.0).abs() < 0.1, format!("{name}: duration {duration:.2} s"));
        check(player.size() == Some((WIDTH as u32, HEIGHT as u32)), format!("{name}: size {:?}", player.size()));

        let playing = Instant::now();
        player.play();
        sleep(Duration::from_millis(2500));
        player.pause();
        let paused = Instant::now();
        let first = screen.since(0);
        check(first.len() > 50 && first.windows(2).all(|w| w[1] == w[0] + 1), format!("{name}: plays picture after picture ({} of them)", first.len()));
        sleep(Duration::from_millis(300));
        let (held, at) = (screen.count(), player.position().unwrap_or(-1.0));
        sleep(Duration::from_millis(800));
        let moved = player.position().unwrap_or(-1.0) - at;
        check(screen.count() == held && moved.abs() < 0.001, format!("{name}: paused, no picture and the position stays at {at:.2} s"));
        let again = Instant::now();
        player.play();
        sleep(Duration::from_millis(2000));
        let sought = Instant::now();

        let mark = screen.count();
        player.seek(1.2);
        sleep(Duration::from_millis(2000));
        let after = screen.since(mark);
        let new = &after[after.iter().take(2).position(|n| *n == 30).unwrap_or(0)..];
        check(new.first() == Some(&30), format!("{name}: seek while playing, picture 30 comes next ({:?})", &after[..after.len().min(4)]));
        check(new.len() > 20 && new.windows(2).all(|w| w[1] == w[0] + 1), format!("{name}: none of the old place follows ({} pictures)", new.len()));
        player.pause();
        let stopped = Instant::now();
        sleep(Duration::from_millis(300));

        let mark = screen.count();
        player.seek(6.0);
        sleep(Duration::from_millis(1000));
        check(screen.since(mark) == [150], format!("{name}: seek while paused shows that picture and no other ({:?})", screen.since(mark)));
        let position = player.position().unwrap_or(-1.0);
        check((position - 6.0).abs() < 0.05, format!("{name}: the position is {position:.2} s"));
        let mark = screen.count();
        player.play();
        sleep(Duration::from_millis(1000));
        let on = screen.since(mark);
        check(on.len() > 15 && (150..=151).contains(&on[0]) && on.windows(2).all(|w| w[1] == w[0] + 1), format!("{name}: play goes on from there ({:?})", &on[..on.len().min(3)]));

        player.seek(8.5);
        check(screen.wait(State::Ended), format!("{name}: the end is told"));
        let last = screen.since(0).last().copied();
        check(last == Some(FRAMES - 1), format!("{name}: the last picture is number {last:?}"));
        let mark = screen.count();
        sleep(Duration::from_millis(300));
        check(screen.count() == mark, format!("{name}: nothing comes after the end"));
        player.seek(2.0);
        check(screen.wait(State::Ready), format!("{name}: a seek from the end makes it ready"));
        sleep(Duration::from_millis(500));
        check(screen.since(mark) == [50], format!("{name}: and shows that picture, paused ({:?})", screen.since(mark)));
        player.seek(9.0);
        player.play();
        let is_again = screen.wait(State::Ended);
        let last = screen.since(mark).last().copied();
        check(is_again && last == Some(FRAMES - 1), format!("{name}: it comes to its end again ({last:?})"));
        player.seek(2.0);
        screen.wait(State::Ready);

        screen.sync(playing, paused, &format!("{name}: playing"));
        screen.sync(again, sought, &format!("{name}: after the pause"));
        screen.sync(sought + Duration::from_millis(100), stopped, &format!("{name}: after the seek"));

        player.play();
        sleep(Duration::from_millis(500));
        check(is_open(path), format!("{name}: the file is open while the player is"));
        let start = Instant::now();
        drop(player);
        let closing = start.elapsed().as_secs_f64();
        let (pictures, clicks) = (screen.count(), screen.0.lock().unwrap().clicks.len());
        sleep(Duration::from_millis(800));
        check(screen.count() == pictures && screen.0.lock().unwrap().clicks.len() == clicks && closing < 2.0, format!("{name}: closed while playing, in {closing:.2} s, nothing follows"));
        check(!is_open(path), format!("{name}: closed, the file is let go"));
    }

    fn within(seconds: u64, is: impl Fn() -> bool) -> bool {
        let start = Instant::now();
        while !is() && start.elapsed() < Duration::from_secs(seconds) {
            sleep(Duration::from_millis(20));
        }
        is()
    }

    /// A decoder that misbehaves: one state, and the player goes on living.
    fn faults(stand: &Stand, clip: &Path) {
        for (mode, what, expected) in [
            (Mode::Busy, "busy", State::Busy),
            (Mode::BusyUnread, "busy before the call is read", State::Busy),
            (Mode::ClosesOwing, "it ends with packets not taken", State::Unreadable),
            (Mode::Unsupported, "a profile that it does not decode", State::Unsupported),
            (Mode::Closes, "it ends in the middle", State::Unreadable),
            (Mode::Unsealed, "a pool that is not sealed", State::Unreadable),
            (Mode::PastThePool, "a picture past the pool", State::Unreadable),
            (Mode::SlotNotFree, "a picture of a slot that is not free", State::Unreadable),
            (Mode::Nonsense, "nonsense", State::Unreadable),
            (Mode::AsksForever, "it asks for memory again and again", State::Unreadable),
            (Mode::ClosesHolding, "it goes with every slot filled", State::Unreadable),
        ] {
            *stand.mode.lock().unwrap() = mode;
            let screen = Screen::default();
            let player = screen.open(clip);
            let start = Instant::now();
            // Some of these show themselves only once it plays.
            within(3, || screen.state() != State::Opening);
            player.play();
            // Well under the time that a silent decoder is given.
            let is_told = within(8, || screen.state() == expected) && start.elapsed() < Duration::from_secs(8);
            sleep(Duration::from_millis(500));
            let states = screen.0.lock().unwrap().states.clone();
            // What the error held is given back while the player is still there.
            let is_given_back = within(3, || mapped() == 0);
            check(is_given_back, format!("{what}: the pictures' memory is given back ({} left)", mapped()));
            player.seek(1.0);
            player.pause();
            let start = Instant::now();
            drop(player);
            let is_closed = within(5, || stand.live.load(Ordering::SeqCst) == 0);
            check(is_told && states.last() == Some(&expected) && start.elapsed() < Duration::from_secs(5) && is_closed, format!("{what}: {expected:?}, and closed ({states:?}, streams left {})", stand.live.load(Ordering::SeqCst)));
        }

        // Busy is not tried again by itself; opened anew, once there is room, the file plays.
        *stand.mode.lock().unwrap() = Mode::Busy;
        let asked = stand.pictures.load(Ordering::SeqCst);
        let screen = Screen::default();
        let player = screen.open(clip);
        screen.wait(State::Busy);
        *stand.mode.lock().unwrap() = Mode::Good;
        sleep(Duration::from_millis(1500));
        let asked = stand.pictures.load(Ordering::SeqCst) - asked;
        check(asked == 1 && screen.state() == State::Busy, format!("a busy decoder is asked once ({asked} times, {:?})", screen.state()));
        drop(player);
        let screen = Screen::default();
        let player = screen.open(clip);
        check(screen.wait(State::Ready), format!("opened anew once there is room, it is ready ({:?})", screen.state()));
        drop(player);

        *stand.mode.lock().unwrap() = Mode::LateFlushed;
        let screen = Screen::default();
        let player = screen.open(clip);
        screen.wait(State::Ready);
        player.play();
        sleep(Duration::from_millis(1000));
        let mark = screen.count();
        player.seek(4.0);
        sleep(Duration::from_millis(1500));
        let after = screen.since(mark);
        check(!after.contains(&255) && after.contains(&100) && after.len() > 15 && screen.state() == State::Ready, format!("old pictures before a late Flushed are not shown ({:?}, {:?})", &after[..after.len().min(5)], screen.state()));
        drop(player);

        *stand.mode.lock().unwrap() = Mode::Silent;
        let screen = Screen::default();
        let player = screen.open(clip);
        sleep(Duration::from_millis(1000));
        let start = Instant::now();
        player.seek(5.0);
        player.pause();
        drop(player);
        let took = start.elapsed().as_secs_f64();
        check(took < 2.0 && screen.state() == State::Opening, format!("a silent decoder holds neither a seek nor the closing ({took:.2} s)"));
        let screen = Screen::default();
        let player = screen.open(clip);
        check(screen.wait(State::Unreadable), format!("a silent decoder is told after its time ({:?})", screen.state()));
        drop(player);
        *stand.mode.lock().unwrap() = Mode::Good;
    }

    fn colors(stand: &Stand, clip: &Path) {
        for (mode, what, matrix, is_full, chroma) in [
            (Mode::Good, "8 bits, nothing named: BT.601 by the lines, limited", Matrix::Bt601, false, (100, 150)),
            (Mode::TenBits, "10 bits, BT.2020 full range by the picture", Matrix::Bt2020, true, (100, 150)),
        ] {
            *stand.mode.lock().unwrap() = mode;
            let screen = Screen::default();
            let player = screen.open(clip);
            screen.wait(State::Ready);
            player.seek(6.0);
            sleep(Duration::from_millis(500));
            let seen = screen.0.lock().unwrap();
            let got = seen.last.map(|(form, low, high, u, v)| (form.color.matrix, form.color.is_full_range, low, high, u, v));
            let want = Some((matrix, is_full, 16, 235, chroma.0, chroma.1));
            check(got == want && seen.pictures.last().map(|p| p.1) == Some(150), format!("{what} ({got:?})"));
        }
        *stand.mode.lock().unwrap() = Mode::Good;
    }

    /// Pools of pictures that this process maps to read: the client's, not the stand-in's.
    fn mapped() -> usize {
        let maps = std::fs::read_to_string("/proc/self/maps").expect("maps");
        maps.lines().filter(|line| line.contains("/memfd:kit-video-pool") && line.contains(" r--s ")).count()
    }

    /// The memory of the pictures, made by the client: its changes, and what becomes of it.
    fn memory(stand: &Stand, clip: &Path) {
        let play = |mode: Mode| {
            *stand.mode.lock().unwrap() = mode;
            let screen = Screen::default();
            let player = screen.open(clip);
            screen.wait(State::Ready);
            player.play();
            (screen, player)
        };

        let (screen, player) = play(Mode::Good);
        sleep(Duration::from_millis(1000));
        check(mapped() == 1 && screen.state() == State::Ready, format!("one pool while it plays ({})", mapped()));
        player.pause();
        drop(player);
        check(within(3, || mapped() == 0), format!("closed, its memory is given back ({} left)", mapped()));

        let asked = stand.given_pools.load(Ordering::SeqCst);
        let (screen, player) = play(Mode::AsksAtSeek);
        sleep(Duration::from_millis(1000));
        let mark = screen.count();
        player.seek(6.0);
        sleep(Duration::from_millis(1500));
        let after = screen.since(mark);
        let asked = stand.given_pools.load(Ordering::SeqCst) - asked;
        check(asked == 2 && after.contains(&150) && screen.state() == State::Ready, format!("memory asked for in a seek is given, and the seek is done ({asked} given, {:?}, {:?})", &after[..after.len().min(4)], screen.state()));
        check(mapped() == 1, format!("the pool before it is given back ({})", mapped()));
        drop(player);

        let (screen, player) = play(Mode::Resizes);
        let first = player.size();
        sleep(Duration::from_millis(2500));
        let numbers = screen.since(0);
        check(first == Some((WIDTH as u32, HEIGHT as u32)) && player.size() == Some((WIDTH as u32, TALL as u32)) && screen.state() == State::Ready, format!("a size that changes in the middle is followed ({first:?}, {:?}, {:?})", player.size(), screen.state()));
        check(numbers.len() > 45 && numbers.windows(2).all(|w| w[1] == w[0] + 1), format!("and no picture is lost by it ({} of them)", numbers.len()));
        check(mapped() == 1, format!("the pool of the old size is given back ({})", mapped()));
        drop(player);

        for (said, seen, what) in [
            ((2, 1), 2 * WIDTH, "pixels twice as wide as high"),
            ((1, 2), WIDTH / 2, "pixels twice as high as wide"),
            ((0, 0), WIDTH, "a shape that is not said: square"),
            ((u32::MAX, 1), WIDTH, "a shape that no picture has: square"),
        ] {
            *stand.shape.lock().unwrap() = said;
            let (screen, player) = play(Mode::Good);
            sleep(Duration::from_millis(300));
            let size = player.size();
            check(size == Some((seen as u32, HEIGHT as u32)) && screen.state() == State::Ready, format!("{what}: drawn {size:?}"));
            drop(player);
        }
        *stand.shape.lock().unwrap() = (0, 0);

        // No room: no file of this process may grow past a page, so memory of that size cannot be made.
        // SAFETY: the limit is read, lowered and put back; the signal that goes with it is ignored.
        let before = unsafe {
            libc::signal(libc::SIGXFSZ, libc::SIG_IGN);
            let mut before: libc::rlimit = std::mem::zeroed();
            libc::getrlimit(libc::RLIMIT_FSIZE, &mut before);
            let small = libc::rlimit { rlim_cur: 4096, rlim_max: before.rlim_max };
            libc::setrlimit(libc::RLIMIT_FSIZE, &small);
            before
        };
        let (screen, player) = play(Mode::Good);
        let is_told = within(8, || screen.state() == State::Busy);
        let (state, count, left) = (screen.state(), screen.count(), mapped());
        // SAFETY: as above.
        unsafe { libc::setrlimit(libc::RLIMIT_FSIZE, &before) };
        check(is_told && count == 0 && left == 0, format!("no room for the pictures: the film says so, and the app stays ({state:?}, {left} left)"));
        drop(player);
        let (screen, player) = play(Mode::Good);
        check(screen.state() == State::Ready, format!("with room again it plays ({:?})", screen.state()));
        drop(player);
        *stand.mode.lock().unwrap() = Mode::Good;
    }

    /// A connection closed before any answer: tried once more, then as with no decoder.
    fn closed_unanswered(stand: &Stand, clip: &Path) {
        let close = |count: usize| {
            stand.to_close.store(count, Ordering::SeqCst);
            stand.closed.store(0, Ordering::SeqCst);
        };
        let closed = || stand.closed.load(Ordering::SeqCst);

        close(1);
        let screen = Screen::default();
        let player = screen.open(clip);
        let is_ready = screen.wait(State::Ready);
        player.play();
        sleep(Duration::from_millis(1000));
        check(is_ready && closed() == 1 && screen.count() > 10 && screen.state() == State::Ready, format!("closed once with no answer, then answered: it plays ({:?}, {} closed)", screen.state(), closed()));
        drop(player);

        close(usize::MAX);
        let screen = Screen::default();
        let player = screen.open(clip);
        let is_told = screen.wait(State::Unsupported);
        sleep(Duration::from_millis(1200));
        // Each of its two streams twice at the most, and the pictures' or the sound's twice at the least.
        check(is_told && (2..=4).contains(&closed()) && screen.count() == 0, format!("closed twice: as with no decoder ({:?}, {} connections)", screen.state(), closed()));
        drop(player);

        close(usize::MAX);
        let threads = || std::fs::read_dir("/proc/self/task").expect("threads").count();
        sleep(Duration::from_millis(500));
        let before = threads();
        let screen = Screen::default();
        let player = screen.open(clip);
        let is_asked = within(5, || closed() >= 1);
        sleep(Duration::from_millis(50));
        let asked = closed();
        let start = Instant::now();
        drop(player);
        let took = start.elapsed().as_secs_f64();
        sleep(Duration::from_millis(1500));
        let left = threads().saturating_sub(before);
        check(is_asked && took < 0.3 && closed() == asked && left == 0, format!("closed while it waits to try again: nothing is left running ({took:.2} s, {asked} then {} connections, {left} threads)", closed()));
        close(0);
    }

    /// The chip's decoder comes first: another element that decodes H.264 here is taken as one.
    fn chips(stand: &Stand, clip: &Path) {
        // One that no chip has, but that takes H.264 where this machine has it.
        let decoder = ["openh264dec", "avdec_h264"].into_iter().find(|name| {
            Command::new("gst-inspect-1.0").arg(name).output().is_ok_and(|o| o.status.success())
        });
        let Some(decoder) = decoder else {
            println!("UNJUDGED system: no H.264 decoder here to take as a chip's");
            return;
        };
        kit_video::pretend_chip(Some(decoder));
        let before = stand.pictures.load(Ordering::SeqCst);
        let screen = Screen::default();
        let player = screen.open(clip);
        let is_ready = screen.wait(State::Ready);
        player.play();
        sleep(Duration::from_millis(1000));
        let asked = stand.pictures.load(Ordering::SeqCst) - before;
        check(is_ready && player.way().decoder == decoder && asked == 0 && screen.count() > 10, format!("a chip's decoder comes first ({:?}, the system's asked {asked} times)", player.way()));
        drop(player);
        kit_video::pretend_chip(None);
    }

    /// A chip's decoder that is there and does not take the stream: the system's after it.
    fn leaves_the_chip(clip: &Path) {
        // An element that there is, and that decodes nothing.
        kit_video::pretend_chip(Some("identity"));
        let screen = Screen::default();
        let player = screen.open(clip);
        let is_ready = screen.wait(State::Ready);
        player.play();
        sleep(Duration::from_millis(1000));
        check(is_ready && player.way().decoder == "system" && screen.count() > 10 && screen.state() == State::Ready, format!("a chip that does not do it: the system's decoder ({:?}, {:?})", player.way(), screen.state()));
        drop(player);
        kit_video::pretend_chip(None);
    }

    /// Ten seconds of numbered pictures with a click at every tenth, by the encoders of `ffmpeg`.
    fn make(ffmpeg: &Path, dir: &Path, name: &str, encoder: &str, format: &str) {
        let mut pictures = File::create(dir.join("pictures")).unwrap();
        let mut sound = File::create(dir.join("sound")).unwrap();
        for n in 0..FRAMES {
            let row: Vec<u8> = (0..8).flat_map(|bit| [if n >> bit & 1 == 1 { 0xeb } else { 0x10 }; WIDTH / 8]).collect();
            let mut picture = row.repeat(HEIGHT);
            picture.resize(WIDTH * HEIGHT * 3 / 2, 128);
            pictures.write_all(&picture).unwrap();
            let samples: Vec<u8> = (0..RATE / FPS)
                .map(|i| if n % EVERY == 0 && i < 96 { if i / 12 % 2 == 0 { 0.9f32 } else { -0.9 } } else { 0.0 })
                .flat_map(f32::to_le_bytes)
                .collect();
            sound.write_all(&samples).unwrap();
        }
        let line = format!(
            "-hide_banner -loglevel error -y -f rawvideo -pix_fmt yuv420p -s {WIDTH}x{HEIGHT} -r {FPS} -i pictures -f f32le -ar {RATE} -ac 1 -i sound \
             -c:v {encoder} -preset medium -crf 18 -bf 2 -g 50 -pix_fmt {format} -c:a aac -b:a 128k {name}"
        );
        let status = Command::new(ffmpeg).args(line.split_whitespace()).current_dir(dir).status().expect("ffmpeg");
        assert!(status.success(), "BROKEN: {name} was not made");
    }

    pub fn main() {
        std::thread::spawn(|| {
            sleep(Duration::from_secs(300));
            println!("FAIL  system: the check did not end in 300 s");
            std::process::exit(1);
        });
        let dir: PathBuf = std::env::temp_dir().join(format!("kit-system-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let dir = std::fs::canonicalize(dir).unwrap();
        // SAFETY: no other thread reads the environment yet.
        unsafe {
            std::env::set_var("GST_REGISTRY", dir.join("player.bin"));
            std::env::set_var("PULSE_SERVER", format!("unix:{}", dir.join("no-server").display()));
        }
        let real = std::env::var_os("KIT_MEDIA_SERVICE").map(PathBuf::from);
        let stand = Arc::new(Stand::default());
        let socket = dir.join("decode");
        serve(stand.clone(), UnixListener::bind(&socket).unwrap(), real.clone());
        let data = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/data");

        if real.is_some() {
            let ffmpeg = PathBuf::from(std::env::var_os("KIT_FFMPEG").expect("KIT_FFMPEG"));
            kit_video::use_decoder_socket(Some(socket));
            for (name, encoder, format) in [("h264.mp4", "libx264", "yuv420p"), ("hevc.mp4", "libx265", "yuv420p"), ("h264-10.mp4", "libx264", "yuv420p10le"), ("hevc-10.mp4", "libx265", "yuv420p10le")] {
                make(&ffmpeg, &dir, name, encoder, format);
                plays(&dir.join(name), name);
            }
        } else {
            // Without a decoder such a file is unsupported, as it was.
            kit_video::use_decoder_socket(Some(dir.join("nothing")));
            for name in ["h264-aac.mp4", "hevc-aac.mp4"] {
                let screen = Screen::default();
                let player = screen.open(&data.join(name));
                check(screen.wait(State::Unsupported) && screen.count() == 0, format!("{name}: no decoder on this computer, unsupported ({:?})", screen.state()));
                drop(player);
            }
            kit_video::use_decoder_socket(Some(socket));
            for name in ["h264-aac.mp4", "hevc-aac.mp4"] {
                plays(&data.join(name), name);
            }
            colors(&stand, &data.join("h264-aac.mp4"));
            chips(&stand, &data.join("h264-aac.mp4"));
            leaves_the_chip(&data.join("h264-aac.mp4"));
            faults(&stand, &data.join("h264-aac.mp4"));
            memory(&stand, &data.join("h264-aac.mp4"));
            closed_unanswered(&stand, &data.join("h264-aac.mp4"));
            let wrongs = stand.wrongs.lock().unwrap().clone();
            check(wrongs.is_empty(), format!("the client broke no rule of the protocol ({wrongs:?})"));
        }
        let _ = std::fs::remove_dir_all(&dir);
        let failed = FAILED.load(Ordering::SeqCst);
        println!("{} system: {failed} failed, {} passed", if failed == 0 { "PASS " } else { "FAIL " }, PASSED.load(Ordering::SeqCst));
        std::process::exit(i32::from(failed != 0));
    }
}
