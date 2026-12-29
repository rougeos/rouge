// SPDX-License-Identifier: MIT OR Apache-2.0
//! The binary messages of com.rougeos.Media, version 2, after `Open`'s reply.
//! One file, no dependency: a program under any licence may take it as it is
//! (`#[path]`), or write its own from this text.
//!
//! # A connection
//!
//! The socket is `$XDG_RUNTIME_DIR/rouge-media/decode` (`AF_UNIX`,
//! `SOCK_STREAM`), and one connection is one stream. It begins with the varlink
//! calls of `com.rougeos.Media.varlink`, beside this: `Formats` if wanted, then
//! `Open` with `"upgrade": true` and `"version": 2`. A varlink message is JSON
//! ending in a zero byte. After `Open`'s reply, `{"parameters":{"version":2}}`,
//! the same socket carries the binary messages below, both ways, until either
//! side closes it. A client may send its first packets right after `Open`
//! without waiting for the reply.
//!
//! # Messages
//!
//! A message is a `u32` length, then that many bytes: one byte of type, then
//! the fields in the order given at [`Request`] and [`Reply`]. All integers are
//! little-endian and nothing is padded. So `Drain` is the five bytes
//! `01 00 00 00 03`.
//!
//! # The rules of a stream
//!
//! ## Reading and writing
//!
//! - **Read while you write.** The service writes as soon as it has something;
//!   a client that only reads after it has written everything stops itself.
//! - **Keep the writing side open** until you are done with the stream. Its end
//!   (`shutdown`, `close`) is the end of the stream, whatever is still under
//!   way.
//! - **A quiet stream stays.** A paused video may send nothing for hours, and
//!   may take nothing: the service waits. Only what is begun has a time limit:
//!   the opening, and a message of which a part has come (60 s for each next
//!   part).
//!
//! ## Packets
//!
//! - A packet is one access unit (H.264, H.265) or one AAC frame, of 1 to
//!   [`PACKET_MAX`] bytes.
//! - **At most [`PACKETS_AHEAD`] packets not yet taken.** The service sends one
//!   [`Reply::Taken`] for every [`Request::Packet`], when it has given it to
//!   the decoder or dropped it for a flush. A client counts them and holds its
//!   packets back; a packet past the limit ends the stream
//!   ([`Refusal::TooManyPackets`]). The other messages do not count: `Release`,
//!   `Pool`, `Drain` and `Flush` may be sent at any time.
//! - **Times** (`pts`) are any `i64` of the client's, in the client's unit,
//!   handed back unchanged with what that packet became. [`NO_PTS`] means none,
//!   both ways. Of two packets that make one picture (field pictures) the
//!   picture has the first one's.
//! - **Nothing is guessed.** What the stream does not say of a picture or of a
//!   sound is given as "not known".
//!
//! ## Pools: the memory of the pictures is the app's own
//!
//! Sound comes in the message itself. Pictures come in shared memory which the
//! client makes: a *pool* of `slots` slots of `slot_size` bytes.
//!
//! - **The service asks** with [`Reply::NeedPool`]. The client makes
//!   `size = slots * slot_size` bytes:
//!   1. `memfd_create` with `MFD_CLOEXEC | MFD_ALLOW_SEALING | MFD_NOEXEC_SEAL`
//!      (no `MFD_HUGETLB`);
//!   2. `ftruncate` to exactly `size`;
//!   3. `fallocate(fd, 0, 0, size)`, all of it. If this fails the app is short
//!      of memory: give the stream up;
//!   4. no seal of its own (`F_SEAL_EXEC`, which `MFD_NOEXEC_SEAL` sets, is
//!      expected);
//!   5. send [`Request::Pool`] with the same number.
//! - **The descriptor goes with the `Pool` message** (`SCM_RIGHTS`): one
//!   `sendmsg` of its 9 bytes and the one descriptor. If it takes fewer bytes,
//!   send the rest without the descriptor. No other message carries a
//!   descriptor: one that does ends the stream.
//! - A memfd is given once: a new one for each `NeedPool`.
//! - The service seals it against shrinking, growing, new writable maps, holes
//!   and further seals. The client maps it `PROT_READ` (before or after
//!   sending), may close the descriptor then, and checks every offset of a
//!   picture against the size.
//! - Memory that is not as asked ends the stream ([`Refusal::BadPool`]).
//! - **Every `NeedPool` is answered**, at any time it arrives: also after a
//!   `Flush` was sent and before its `Flushed`, and after a `Drain`. The service
//!   asks for one at a time and **gives no picture until it has it**.
//! - **A `NeedPool` retires the pool before it.** No further picture goes into
//!   that pool. The client keeps its mapping while it holds pictures of it, and
//!   unmaps it at the release of the last one (at once if it holds none); the
//!   service lets go of it then too.
//! - A pool that has not been retired stays in use, across `Flush` and
//!   `Drained` too.
//! - A `NeedPool` may follow a `Pool` with no picture between them: the size
//!   changed again, or the memory given was not all in the machine's memory (it
//!   is swapping). It is answered like any other. The service asks twice again
//!   for that, then closes the connection.
//! - A number is not given to two pools that are held at once.
//!
//! ## Pictures and their release
//!
//! - **Every picture is released** ([`Request::Release`]) once read. A pool has
//!   [`POOL_SLOTS`] slots; with none free the service waits.
//! - **Release without waiting for anything else:** not for another picture,
//!   not for a `NeedPool`, not for `Drained`. The service holds
//!   [`POOLS_MAX`] pools at the most; with a new size and no room for its pool,
//!   it goes on only when one pool has **all** its slots released.
//! - A `Release` of a pool or slot that is not held is answered with
//!   [`Refusal::UnknownSlot`] and changes nothing.
//!
//! ## Drain, seek, end
//!
//! - **[`Request::Drain`]** asks for all that the decoder holds back; then
//!   [`Reply::Drained`] comes, once. Several `Drain`s with no `Packet` and no
//!   `Flush` between them are one and have one `Drained`, however far apart
//!   they are sent. A `Drain` with no packet before it (at the start of a
//!   stream, or right after a `Flush`) has its `Drained` too.
//! - **After `Drained` the stream goes on**: packets, and a `Flush`, are taken
//!   as at any other time.
//! - **A seek** is [`Request::Flush`] with a number of the client's. Pictures
//!   and sound from before it may already be on the way, up to
//!   [`Reply::Flushed`] with that number: discard them, and go on releasing
//!   pictures, answering `NeedPool` and counting `Taken` as ever. A `Drain` sent
//!   before the `Flush` and not yet answered is dropped with the packets (its
//!   `Drained` may still be among what comes before `Flushed`).
//! - After [`Reply::Unsupported`] or a [`Refusal`] other than `UnknownSlot` the
//!   service closes the connection. A connection that closes without either:
//!   the service failed, or had no room for one more stream.

/// The newest version spoken here.
pub const VERSION: u32 = 2;
/// The `pts` that means none.
pub const NO_PTS: i64 = i64::MIN;
/// The longest compressed packet.
pub const PACKET_MAX: usize = 8 << 20;
/// The longest `config` of `Open`, before base64.
pub const CONFIG_MAX: usize = 64 << 10;
/// The longest call of `Formats` or `Open`, without its zero byte.
pub const CALL_MAX: usize = 128 << 10;
/// Packets a client may have sent and not yet had `Taken` for.
pub const PACKETS_AHEAD: usize = 16;
/// Slots of a pool.
pub const POOL_SLOTS: u32 = 6;
/// Pools held at once, the current one among them.
pub const POOLS_MAX: usize = 3;
/// The longer and the shorter side of the largest picture.
pub const SIDE_LONG: u32 = 4096;
pub const SIDE_SHORT: u32 = 2304;
/// The most channels of sound.
pub const CHANNELS_MAX: u32 = 8;
/// The longest message of the service (sound is the longest).
pub const REPLY_MAX: usize = 1 << 20;
/// The longest message of a client.
pub const REQUEST_MAX: usize = 9 + PACKET_MAX;

/// What a client sends.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Request {
    /// 1: `pts: i64`, then the compressed packet (at most [`PACKET_MAX`]).
    Packet { pts: i64, data: Vec<u8> },
    /// 2: `pool: u32, slot: u32`.
    Release { pool: u32, slot: u32 },
    /// 3: no fields. Give what is held back, then `Drained`.
    Drain,
    /// 4: `number: u32`. Forget all sent so far.
    Flush { number: u32 },
    /// 5: `pool: u32`, with the descriptor: the memory asked for by
    /// [`Reply::NeedPool`].
    Pool { pool: u32 },
}

/// Why the service cannot decode a stream. On the wire a byte: 1 codec, 2
/// profile, 3 size, 4 version.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Reason {
    Codec = 1,
    Profile = 2,
    Size = 3,
    Version = 4,
}

impl Reason {
    pub fn name(self) -> &'static str {
        match self {
            Reason::Codec => "codec",
            Reason::Profile => "profile",
            Reason::Size => "size",
            Reason::Version => "version",
        }
    }
}

/// What a client did wrong. On the wire a byte: the numbers below.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Refusal {
    /// `Release` of what is not held. The stream goes on.
    UnknownSlot = 1,
    /// Past [`PACKETS_AHEAD`].
    TooManyPackets = 2,
    /// Not a message of this list.
    BadMessage = 3,
    /// [`Request::Pool`] that was not asked for, or memory that is not as
    /// [`Reply::NeedPool`] asked.
    BadPool = 4,
}

/// The pixels of a picture, all planes 4:2:0.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Format {
    /// 8-bit: Y, U, V.
    I420 = 1,
    /// 10-bit in the low bits of little-endian 16-bit words.
    I420x10 = 2,
}

/// A picture in a slot of a pool. Its fields, in this order: `pool: u32, slot:
/// u32, pts: i64, width: u32, height: u32, crop: [u32; 4]` (left, top, width,
/// height)`, format: u8` (1 I420, 2 10-bit)`, matrix: u8, range: u8, transfer:
/// u8, primaries: u8, interlaced: u8, offsets: [u32; 3], strides: [u32; 3],
/// sar_num: u32, sar_den: u32`; with the type byte, 79 bytes. The planes are Y,
/// U, V, each row by row, `strides` bytes apart, from `offsets` in the pool;
/// all three lie inside the slot, which begins at `slot * slot_size`.
/// `matrix`, `transfer`, `primaries` are the code
/// points of ITU-T H.273 (2: not known); `range` is 1 limited, 2 full, 0 not
/// known. `interlaced` is 0 no, 1 top field first, 2 bottom field first; such a
/// picture holds both fields, woven row by row as they come. The
/// crop is the part to show of the planes, which are of `width` x `height`;
/// the service crops by itself, so it is the whole today. The chroma planes
/// are half of each side, rounded up. `sar_num`:`sar_den` is the shape of one
/// sample (the pixel), its width to its height, as the stream says it; 0 and 0:
/// not known. A picture is shown `width * sar_num / sar_den` wide for `height`
/// high.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Picture {
    pub pool: u32,
    pub slot: u32,
    pub pts: i64,
    pub width: u32,
    pub height: u32,
    pub crop: [u32; 4],
    pub format: Format,
    pub matrix: u8,
    pub range: u8,
    pub transfer: u8,
    pub primaries: u8,
    pub interlaced: u8,
    /// From the start of the pool, in bytes.
    pub offsets: [u32; 3],
    /// Bytes from one row to the next.
    pub strides: [u32; 3],
    /// The shape of one sample: its width to its height.
    pub sar_num: u32,
    pub sar_den: u32,
}

/// What the service sends.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Reply {
    /// 16: `pool: u32, slots: u32, slot_size: u32`: the client is to make this
    /// memory and give it with [`Request::Pool`]; the pool before it is
    /// retired.
    NeedPool { pool: u32, slots: u32, slot_size: u32 },
    /// 17: the fields of [`Picture`], in its order (`format` a byte).
    Picture(Picture),
    /// 18: `pts: i64, rate: u32, channels: u32, layout: u64`, then interleaved
    /// `f32`. `layout` is the mask of WAVE's channel positions
    /// (`WAVEFORMATEXTENSIBLE.dwChannelMask`: 1 front left, 2 front right, 4
    /// front centre, 8 low frequency, and on), and the channels of a sample
    /// come in the order of its bits, the lowest first. 0: not known. The
    /// encoder's lead-in is the app's to trim, by the time stamps.
    Sound { pts: i64, rate: u32, channels: u32, layout: u64, samples: Vec<u8> },
    /// 19: no fields. Everything before the `Drain` is out.
    Drained,
    /// 20: `pts: i64`: a packet near that time was damaged ([`NO_PTS`]: the time
    /// is not known).
    Damaged { pts: i64 },
    /// 21: `number: u32`.
    Flushed { number: u32 },
    /// 22: `reason: u8`. The stream itself says what is not decoded here.
    Unsupported { reason: Reason },
    /// 23: `code: u8`.
    Refused { code: Refusal },
    /// 24: no fields. One packet taken (see the rules).
    Taken,
}

/// Not a message of this protocol.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Bad;

/// The first whole message of `buffer`: its type, its body, and how many bytes
/// it took. `Ok(None)`: not all of it is there yet. A length past `max` is
/// refused before anything waits for it.
pub fn frame(buffer: &[u8], max: usize) -> Result<Option<(u8, &[u8], usize)>, Bad> {
    let Some(head) = buffer.get(..4) else { return Ok(None) };
    let length = u32::from_le_bytes([head[0], head[1], head[2], head[3]]) as usize;
    if length == 0 || length > max {
        return Err(Bad);
    }
    let Some(body) = buffer.get(4..4 + length) else { return Ok(None) };
    Ok(Some((body[0], &body[1..], 4 + length)))
}

/// The fields of a body, in order; each read fails past the end.
struct Fields<'a>(&'a [u8]);

impl<'a> Fields<'a> {
    fn bytes<const N: usize>(&mut self) -> Result<[u8; N], Bad> {
        let head = self.0.get(..N).ok_or(Bad)?;
        self.0 = &self.0[N..];
        head.try_into().map_err(|_| Bad)
    }
    fn u8(&mut self) -> Result<u8, Bad> {
        Ok(self.bytes::<1>()?[0])
    }
    fn u32(&mut self) -> Result<u32, Bad> {
        Ok(u32::from_le_bytes(self.bytes()?))
    }
    fn i64(&mut self) -> Result<i64, Bad> {
        Ok(i64::from_le_bytes(self.bytes()?))
    }
    fn rest(&mut self) -> &'a [u8] {
        std::mem::take(&mut self.0)
    }
    fn end<T>(self, value: T) -> Result<T, Bad> {
        if self.0.is_empty() {
            Ok(value)
        } else {
            Err(Bad)
        }
    }
}

/// A message with its length, built in `out`.
fn message(out: &mut Vec<u8>, kind: u8, fill: impl FnOnce(&mut Vec<u8>)) {
    let start = out.len();
    out.extend_from_slice(&[0; 4]);
    out.push(kind);
    fill(out);
    let length = (out.len() - start - 4) as u32;
    out[start..start + 4].copy_from_slice(&length.to_le_bytes());
}

fn put(out: &mut Vec<u8>, value: u32) {
    out.extend_from_slice(&value.to_le_bytes());
}

impl Request {
    /// Appends the message to `out`.
    pub fn encode(&self, out: &mut Vec<u8>) {
        match self {
            Request::Packet { pts, data } => message(out, 1, |o| {
                o.extend_from_slice(&pts.to_le_bytes());
                o.extend_from_slice(data);
            }),
            Request::Release { pool, slot } => message(out, 2, |o| {
                put(o, *pool);
                put(o, *slot);
            }),
            Request::Drain => message(out, 3, |_| {}),
            Request::Flush { number } => message(out, 4, |o| put(o, *number)),
            Request::Pool { pool } => message(out, 5, |o| put(o, *pool)),
        }
    }

    pub fn decode(kind: u8, body: &[u8]) -> Result<Request, Bad> {
        let mut f = Fields(body);
        match kind {
            1 => {
                let pts = f.i64()?;
                let data = f.rest();
                if data.is_empty() || data.len() > PACKET_MAX {
                    return Err(Bad);
                }
                Ok(Request::Packet { pts, data: data.to_vec() })
            }
            2 => {
                let (pool, slot) = (f.u32()?, f.u32()?);
                f.end(Request::Release { pool, slot })
            }
            3 => f.end(Request::Drain),
            4 => {
                let number = f.u32()?;
                f.end(Request::Flush { number })
            }
            5 => {
                let pool = f.u32()?;
                f.end(Request::Pool { pool })
            }
            _ => Err(Bad),
        }
    }
}

impl Reply {
    pub fn encode(&self, out: &mut Vec<u8>) {
        match self {
            Reply::NeedPool { pool, slots, slot_size } => message(out, 16, |o| {
                put(o, *pool);
                put(o, *slots);
                put(o, *slot_size);
            }),
            Reply::Picture(p) => message(out, 17, |o| {
                put(o, p.pool);
                put(o, p.slot);
                o.extend_from_slice(&p.pts.to_le_bytes());
                put(o, p.width);
                put(o, p.height);
                p.crop.iter().for_each(|v| put(o, *v));
                o.extend_from_slice(&[p.format as u8, p.matrix, p.range, p.transfer, p.primaries, p.interlaced]);
                p.offsets.iter().for_each(|v| put(o, *v));
                p.strides.iter().for_each(|v| put(o, *v));
                put(o, p.sar_num);
                put(o, p.sar_den);
            }),
            Reply::Sound { pts, rate, channels, layout, samples } => message(out, 18, |o| {
                o.extend_from_slice(&pts.to_le_bytes());
                put(o, *rate);
                put(o, *channels);
                o.extend_from_slice(&layout.to_le_bytes());
                o.extend_from_slice(samples);
            }),
            Reply::Drained => message(out, 19, |_| {}),
            Reply::Damaged { pts } => message(out, 20, |o| o.extend_from_slice(&pts.to_le_bytes())),
            Reply::Flushed { number } => message(out, 21, |o| put(o, *number)),
            Reply::Unsupported { reason } => message(out, 22, |o| o.push(*reason as u8)),
            Reply::Refused { code } => message(out, 23, |o| o.push(*code as u8)),
            Reply::Taken => message(out, 24, |_| {}),
        }
    }

    pub fn decode(kind: u8, body: &[u8]) -> Result<Reply, Bad> {
        let mut f = Fields(body);
        match kind {
            16 => {
                let reply = Reply::NeedPool { pool: f.u32()?, slots: f.u32()?, slot_size: f.u32()? };
                f.end(reply)
            }
            17 => {
                let (pool, slot, pts, width, height) = (f.u32()?, f.u32()?, f.i64()?, f.u32()?, f.u32()?);
                let crop = [f.u32()?, f.u32()?, f.u32()?, f.u32()?];
                let format = match f.u8()? {
                    1 => Format::I420,
                    2 => Format::I420x10,
                    _ => return Err(Bad),
                };
                let (matrix, range, transfer) = (f.u8()?, f.u8()?, f.u8()?);
                let (primaries, interlaced) = (f.u8()?, f.u8()?);
                if interlaced > 2 {
                    return Err(Bad);
                }
                let offsets = [f.u32()?, f.u32()?, f.u32()?];
                let strides = [f.u32()?, f.u32()?, f.u32()?];
                let (sar_num, sar_den) = (f.u32()?, f.u32()?);
                let picture = Picture { pool, slot, pts, width, height, crop, format, matrix, range, transfer, primaries, interlaced, offsets, strides, sar_num, sar_den };
                f.end(Reply::Picture(picture))
            }
            18 => {
                let (pts, rate, channels) = (f.i64()?, f.u32()?, f.u32()?);
                let layout = u64::from_le_bytes(f.bytes()?);
                let samples = f.rest().to_vec();
                Ok(Reply::Sound { pts, rate, channels, layout, samples })
            }
            19 => f.end(Reply::Drained),
            20 => {
                let pts = f.i64()?;
                f.end(Reply::Damaged { pts })
            }
            21 => {
                let number = f.u32()?;
                f.end(Reply::Flushed { number })
            }
            22 => {
                let reason = match f.u8()? {
                    1 => Reason::Codec,
                    2 => Reason::Profile,
                    3 => Reason::Size,
                    4 => Reason::Version,
                    _ => return Err(Bad),
                };
                f.end(Reply::Unsupported { reason })
            }
            23 => {
                let code = match f.u8()? {
                    1 => Refusal::UnknownSlot,
                    2 => Refusal::TooManyPackets,
                    3 => Refusal::BadMessage,
                    4 => Refusal::BadPool,
                    _ => return Err(Bad),
                };
                f.end(Reply::Refused { code })
            }
            24 => f.end(Reply::Taken),
            _ => Err(Bad),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn requests() -> Vec<Request> {
        vec![
            Request::Packet { pts: -5, data: vec![1, 2, 3] },
            Request::Release { pool: 2, slot: 5 },
            Request::Drain,
            Request::Flush { number: u32::MAX },
            Request::Pool { pool: 7 },
        ]
    }

    fn replies() -> Vec<Reply> {
        let picture = Picture {
            pool: 1,
            slot: 2,
            pts: 3,
            width: 4,
            height: 5,
            crop: [0, 0, 4, 5],
            format: Format::I420x10,
            matrix: 1,
            range: 2,
            transfer: 16,
            primaries: 9,
            interlaced: 2,
            offsets: [0, 40, 52],
            strides: [8, 4, 4],
            sar_num: 40,
            sar_den: 33,
        };
        vec![
            Reply::NeedPool { pool: 1, slots: 6, slot_size: 4096 },
            Reply::Picture(picture),
            Reply::Sound { pts: 1, rate: 48000, channels: 2, layout: 3, samples: vec![0; 8] },
            Reply::Drained,
            Reply::Damaged { pts: 9 },
            Reply::Flushed { number: 3 },
            Reply::Unsupported { reason: Reason::Size },
            Reply::Refused { code: Refusal::UnknownSlot },
            Reply::Taken,
        ]
    }

    #[test]
    fn every_message_comes_back() {
        for request in requests() {
            let mut bytes = Vec::new();
            request.encode(&mut bytes);
            let (kind, body, size) = frame(&bytes, REQUEST_MAX).unwrap().unwrap();
            assert_eq!(size, bytes.len());
            assert_eq!(Request::decode(kind, body), Ok(request));
        }
        for reply in replies() {
            let mut bytes = Vec::new();
            reply.encode(&mut bytes);
            let (kind, body, _) = frame(&bytes, REPLY_MAX).unwrap().unwrap();
            assert_eq!(Reply::decode(kind, body), Ok(reply));
        }
    }

    #[test]
    fn part_of_a_message_waits_and_a_bad_length_does_not() {
        let mut bytes = Vec::new();
        Request::Packet { pts: 0, data: vec![7; 10] }.encode(&mut bytes);
        for n in 0..bytes.len() {
            assert_eq!(frame(&bytes[..n], REQUEST_MAX), Ok(None), "{n}");
        }
        assert_eq!(frame(&[0, 0, 0, 0], REQUEST_MAX), Err(Bad));
        let past = (REQUEST_MAX as u32 + 1).to_le_bytes();
        assert_eq!(frame(&past, REQUEST_MAX), Err(Bad));
        assert_eq!(Request::decode(3, &[0]), Err(Bad));
        assert_eq!(Request::decode(2, &[0; 9]), Err(Bad));
        let long = vec![0; 8 + PACKET_MAX + 1];
        assert_eq!(Request::decode(1, &long), Err(Bad));
    }

    /// Some minutes of bytes of every kind through both readers:
    /// `FUZZ_SECONDS=300 cargo test --release fuzz -- --ignored`.
    #[test]
    #[ignore]
    fn fuzz_reader() {
        let seconds: u64 = std::env::var("FUZZ_SECONDS").ok().and_then(|s| s.parse().ok()).unwrap_or(60);
        let mut seed = 0x2545f4914f6cdd1du64;
        let mut random = move |below: usize| {
            seed ^= seed << 13;
            seed ^= seed >> 7;
            seed ^= seed << 17;
            (seed % below.max(1) as u64) as usize
        };
        let start = std::time::Instant::now();
        let (mut runs, mut messages) = (0u64, 0u64);
        while start.elapsed().as_secs() < seconds {
            for _ in 0..10_000 {
                let mut bytes = Vec::new();
                for _ in 0..random(5) {
                    match random(2) {
                        0 => requests()[random(5)].encode(&mut bytes),
                        _ => replies()[random(9)].encode(&mut bytes),
                    }
                }
                for _ in 0..random(10) {
                    match random(4) {
                        0 if !bytes.is_empty() => {
                            let at = random(bytes.len());
                            bytes[at] ^= 1 << random(8);
                        }
                        1 => bytes.truncate(random(bytes.len() + 1)),
                        2 => bytes.extend((0..random(40)).map(|_| random(256) as u8)),
                        _ => bytes.insert(random(bytes.len() + 1), random(256) as u8),
                    }
                }
                let mut at = 0;
                while let Ok(Some((kind, body, size))) = frame(&bytes[at..], [REQUEST_MAX, REPLY_MAX, 16][random(3)]) {
                    assert!(size >= 5 && at + size <= bytes.len());
                    assert_eq!(body.len(), size - 5);
                    let _ = Request::decode(kind, body);
                    let _ = Reply::decode(kind, body);
                    at += size;
                    messages += 1;
                }
                runs += 1;
            }
        }
        println!("fuzz: {runs} inputs, {messages} messages, {seconds} s");
    }
}
