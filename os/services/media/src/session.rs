//! One stream after its opening: one thread, which reads the client's messages,
//! feeds the decoder and writes what comes out. The rules a client may count on
//! are in protocol/src/lib.rs.

use std::collections::VecDeque;
use std::io::{self, Read, Write};
use std::os::fd::AsFd;
use std::os::unix::net::UnixStream;
use std::time::Duration;

use rouge_media_protocol::{
    frame, Format, Picture, Reason, Refusal, Reply, Request, NO_PTS, PACKETS_AHEAD, POOLS_MAX, POOL_SLOTS, REQUEST_MAX,
};
use rouge_peer::log;

use crate::ffmpeg::{Decoder, Info, Kind, Step};
use crate::open::{busy, opening, Codec};
use crate::shares::Shares;
use crate::sys::{self, Memory};

/// The rest of a message that has begun has this long for each part of it. A
/// stream that is quiet between messages, or takes nothing, has no limit: a
/// paused video is one.
const BEGUN: Duration = Duration::from_secs(60);

/// Serves one connection to its end. `app` names the caller in the journal;
/// `shares` are its places (None: no share is counted, as for measuring).
pub fn serve(mut socket: UnixStream, app: &str, mut shares: Option<Shares>) {
    let mut buffer = Vec::new();
    // Before a byte is read: what says nothing is counted too.
    if shares.as_mut().is_some_and(|shares| !shares.take_opening()) {
        busy(&mut socket, app);
        return;
    }
    let Some((codec, decoder)) = opening(&mut socket, &mut buffer, app, shares.as_mut()) else { return };
    let mut session = Session {
        _shares: shares,
        socket,
        input: buffer,
        decoder,
        codec,
        queue: VecDeque::new(),
        packets: 0,
        draining: false,
        pools: Vec::new(),
        next_pool: 1,
        pending: false,
    };
    match session.run() {
        Ok(()) => {}
        Err(End::Gone) => {}
        Err(End::Unsupported(reason)) => {
            log!("unsupported: {} in the stream of {app}", reason.name());
            let _ = session.send(&Reply::Unsupported { reason });
        }
        Err(End::Refused(code)) => {
            log!("the client of {app} broke the protocol ({code:?})");
            let _ = session.send(&Reply::Refused { code });
        }
        Err(End::Failed(why)) => log!("the stream of {app} failed: {why}"),
    }
}

/// Why a stream ends.
enum End {
    /// The client went, or left a message half sent.
    Gone,
    Unsupported(Reason),
    Refused(Refusal),
    Failed(String),
}

impl From<io::Error> for End {
    fn from(error: io::Error) -> End {
        match error.kind() {
            io::ErrorKind::BrokenPipe | io::ErrorKind::ConnectionReset => End::Gone,
            _ => End::Failed(error.to_string()),
        }
    }
}

enum Item {
    Packet { pts: i64, data: Vec<u8> },
    Drain,
}

struct Pool {
    number: u32,
    width: u32,
    height: u32,
    format: Format,
    slot_size: usize,
    memory: Memory,
    held: [bool; POOL_SLOTS as usize],
}

impl Pool {
    fn is_of(&self, width: u32, height: u32, format: Format) -> bool {
        (self.width, self.height, self.format) == (width, height, format)
    }
    fn is_empty(&self) -> bool {
        !self.held.iter().any(|&h| h)
    }
}

struct Session {
    /// Before the socket: the place is given back before the client can see
    /// the stream's end and ask for another.
    _shares: Option<Shares>,
    socket: UnixStream,
    /// Bytes read and not yet taken apart.
    input: Vec<u8>,
    decoder: Decoder,
    codec: Codec,
    /// Packets and drains in the order they came, not yet given to the decoder.
    queue: VecDeque<Item>,
    /// Packets in `queue`.
    packets: usize,
    draining: bool,
    /// The last one is the current pool.
    pools: Vec<Pool>,
    next_pool: u32,
    /// The decoder holds a picture that waits for a free slot.
    pending: bool,
}

impl Session {
    fn run(&mut self) -> Result<(), End> {
        loop {
            // Releases and flushes are seen before the next piece of work.
            while sys::has_input(self.socket.as_fd()) {
                self.read()?;
                self.take_messages()?;
            }
            self.take_messages()?;
            if self.pending {
                if !self.deliver()? {
                    self.read()?;
                }
                continue;
            }
            match self.decoder.receive() {
                Ok(info) => {
                    if info.damaged {
                        self.send(&Reply::Damaged { pts: info.pts })?;
                    }
                    self.pending = true;
                    continue;
                }
                Err(Step::Again) => {}
                Err(Step::End) => {
                    if self.draining {
                        self.draining = false;
                        self.decoder.flush();
                        self.send(&Reply::Drained)?;
                        continue;
                    }
                    self.decoder.flush();
                }
                Err(Step::Damaged) => {
                    self.send(&Reply::Damaged { pts: NO_PTS })?;
                    continue;
                }
                Err(Step::Unsupported(reason)) => return Err(End::Unsupported(reason)),
                Err(Step::Done | Step::Fatal) => return Err(End::Failed("the decoder".into())),
            }
            if !self.queue.is_empty() {
                self.feed()?;
                continue;
            }
            self.read()?;
        }
    }

    /// Gives the decoder the next item of the queue.
    fn feed(&mut self) -> Result<(), End> {
        let Some(item) = self.queue.pop_front() else { return Ok(()) };
        match item {
            Item::Packet { pts, data } => {
                let step = self.decoder.send(&data, pts);
                if step == Step::Again {
                    // Cannot be right after `receive` said Again, but harmless.
                    self.queue.push_front(Item::Packet { pts, data });
                    return Ok(());
                }
                self.packets -= 1;
                self.send(&Reply::Taken)?;
                match step {
                    Step::Done => {}
                    Step::Damaged => self.send(&Reply::Damaged { pts })?,
                    Step::Unsupported(reason) => return Err(End::Unsupported(reason)),
                    _ => return Err(End::Failed("the decoder took no packet".into())),
                }
            }
            Item::Drain => match self.decoder.drain() {
                Step::Done => self.draining = true,
                Step::Unsupported(reason) => return Err(End::Unsupported(reason)),
                _ => return Err(End::Failed("the decoder did not drain".into())),
            },
        }
        Ok(())
    }

    /// Writes the decoder's picture or sound out. False: no slot is free yet.
    fn deliver(&mut self) -> Result<bool, End> {
        let Some(info) = self.decoder.current() else { return Err(End::Failed("no frame".into())) };
        let done = match info.kind {
            Kind::Sound { samples, channels, rate, layout } => {
                self.sound(info.pts, samples, channels, rate, layout)?;
                true
            }
            Kind::Picture { .. } => self.picture(info)?,
        };
        self.pending = !done;
        Ok(done)
    }

    fn sound(&mut self, pts: i64, samples: u32, channels: u32, rate: u32, layout: u64) -> Result<(), End> {
        if self.codec.is_video() {
            return Err(End::Failed("sound from a video decoder".into()));
        }
        let mut data = vec![0u8; samples as usize * channels as usize * 4];
        for channel in 0..channels as usize {
            let Some(source) = self.decoder.channel(channel) else { return Err(End::Failed("no channel".into())) };
            for (at, sample) in source.as_chunks::<4>().0.iter().enumerate() {
                let to = (at * channels as usize + channel) * 4;
                data[to..to + 4].copy_from_slice(sample);
            }
        }
        self.send(&Reply::Sound { pts, rate, channels, layout, samples: data })
    }

    fn picture(&mut self, info: Info) -> Result<bool, End> {
        let Kind::Picture { width, height, format, matrix, range, transfer, primaries, interlaced } = info.kind else {
            return Err(End::Failed("not a picture".into()));
        };
        let sample = if format == Format::I420x10 { 2 } else { 1 };
        let (cw, ch) = ((width as usize).div_ceil(2), (height as usize).div_ceil(2));
        let rows = [(width as usize * sample, height as usize), (cw * sample, ch), (cw * sample, ch)];
        if !self.pools.last().is_some_and(|p| p.is_of(width, height, format)) {
            // Older pools that nothing holds are gone at once.
            self.pools.retain(|p| !p.is_empty());
            if self.pools.len() >= POOLS_MAX {
                return Ok(false);
            }
            let bytes: usize = rows.iter().map(|(row, count)| row * count).sum();
            let slot_size = bytes.next_multiple_of(4096);
            let memory = Memory::new(slot_size * POOL_SLOTS as usize)?;
            let number = self.next_pool;
            self.next_pool = self.next_pool.wrapping_add(1);
            let mut message = Vec::new();
            Reply::Pool { pool: number, slots: POOL_SLOTS, slot_size: slot_size as u32 }.encode(&mut message);
            let sent = sys::send_with_file(self.socket.as_fd(), &message, memory.descriptor())?;
            self.socket.write_all(&message[sent..])?;
            self.pools.push(Pool { number, width, height, format, slot_size, memory, held: [false; POOL_SLOTS as usize] });
        }
        let Some(pool) = self.pools.last_mut() else { return Err(End::Failed("no pool".into())) };
        let Some(slot) = pool.held.iter().position(|&h| !h) else { return Ok(false) };
        let start = slot * pool.slot_size;
        let (mut offsets, mut strides, mut offset) = ([0u32; 3], [0u32; 3], start);
        for (index, (row, count)) in rows.into_iter().enumerate() {
            let out = pool.memory.part(offset, row * count).ok_or_else(|| End::Failed("the slot is too small".into()))?;
            if !self.decoder.plane(index, row, count, out) {
                return Err(End::Failed("a plane is not as its picture says".into()));
            }
            offsets[index] = offset as u32;
            strides[index] = row as u32;
            offset += row * count;
        }
        pool.held[slot] = true;
        let picture = Picture {
            pool: pool.number,
            slot: slot as u32,
            pts: info.pts,
            width,
            height,
            crop: [0, 0, width, height],
            format,
            matrix,
            range,
            transfer,
            primaries,
            interlaced,
            offsets,
            strides,
        };
        self.send(&Reply::Picture(picture))?;
        Ok(true)
    }

    fn send(&mut self, reply: &Reply) -> Result<(), End> {
        let mut message = Vec::new();
        reply.encode(&mut message);
        Ok(self.socket.write_all(&message)?)
    }

    /// Waits for bytes. With no message begun, as long as it takes.
    fn read(&mut self) -> Result<(), End> {
        // What is left after `take_messages` is a part of a message.
        self.socket.set_read_timeout((!self.input.is_empty()).then_some(BEGUN))?;
        let mut part = [0u8; 1 << 16];
        loop {
            match self.socket.read(&mut part) {
                Ok(0) => return Err(End::Gone),
                Ok(n) => {
                    self.input.extend_from_slice(&part[..n]);
                    return Ok(());
                }
                Err(e) if e.kind() == io::ErrorKind::Interrupted => {}
                Err(e) if matches!(e.kind(), io::ErrorKind::WouldBlock | io::ErrorKind::TimedOut) => return Err(End::Gone),
                Err(e) => return Err(e.into()),
            }
        }
    }

    /// Acts on every whole message read so far.
    fn take_messages(&mut self) -> Result<(), End> {
        let mut used = 0;
        let result = loop {
            let (request, size) = match frame(&self.input[used..], REQUEST_MAX) {
                Ok(Some((kind, body, size))) => (Request::decode(kind, body), size),
                Ok(None) => break Ok(()),
                Err(_) => break Err(End::Refused(Refusal::BadMessage)),
            };
            used += size;
            let Ok(request) = request else { break Err(End::Refused(Refusal::BadMessage)) };
            if let Err(end) = self.request(request) {
                break Err(end);
            }
        };
        self.input.drain(..used);
        result
    }

    fn request(&mut self, request: Request) -> Result<(), End> {
        match request {
            Request::Packet { pts, data } => {
                if self.packets >= PACKETS_AHEAD {
                    return Err(End::Refused(Refusal::TooManyPackets));
                }
                self.packets += 1;
                self.queue.push_back(Item::Packet { pts, data });
            }
            Request::Drain => {
                // Drains with no packet between them are one: so the queue does
                // not grow without bound. After packets it is another one.
                let waits = match self.queue.back() {
                    Some(last) => matches!(last, Item::Drain),
                    None => self.draining,
                };
                if !waits {
                    self.queue.push_back(Item::Drain);
                }
            }
            Request::Release { pool, slot } => self.release(pool, slot)?,
            Request::Flush { number } => {
                for item in std::mem::take(&mut self.queue) {
                    if matches!(item, Item::Packet { .. }) {
                        self.send(&Reply::Taken)?;
                    }
                }
                self.packets = 0;
                self.pending = false;
                self.draining = false;
                self.decoder.flush();
                self.send(&Reply::Flushed { number })?;
            }
        }
        Ok(())
    }

    fn release(&mut self, pool: u32, slot: u32) -> Result<(), End> {
        let found = self.pools.iter().position(|p| p.number == pool);
        let held = found.and_then(|at| self.pools[at].held.get_mut(slot as usize)).filter(|h| **h);
        let Some(held) = held else {
            return self.send(&Reply::Refused { code: Refusal::UnknownSlot });
        };
        *held = false;
        // An older pool goes with its last slot; the current one stays.
        if let Some(at) = found {
            if at + 1 < self.pools.len() && self.pools[at].is_empty() {
                self.pools.remove(at);
            }
        }
        Ok(())
    }
}
