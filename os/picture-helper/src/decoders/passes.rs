//! The passes of a progressive JPEG that an eighth of each side does not use, left out before
//! libjpeg-turbo sees the file (task T907).
//!
//! At an eighth, a part of the picture that is stored at full size (its brightness, as a rule) comes
//! from the first value of each block alone, yet its other passes are most of the file. Leaving
//! them out is not enough: libjpeg-turbo smooths a picture whose passes have not all come, which
//! changes what it shows, and turbojpeg has no setting against that. So they are replaced by one
//! pass of a few bytes that says all those values are zero. Nothing reads them, and the pixels are
//! the same to the last bit.
//!
//! Only a file understood from its first byte to its end marker, with every value of every part
//! sent in full and in order, is changed. Any other goes to the decoder as it is.

/// More passes than this the decoder refuses; it is left to do so.
pub const SCAN_LIMIT: usize = 500;
/// A copy larger than this would use room that the decoder may need: the file stays as it is.
const MAX_KEPT: usize = 64 << 20;
/// Room for the passes written here: at most 4 parts, of 67 million blocks each.
const ADDED: usize = 32 << 10;
/// The most blocks that one symbol of the written pass covers.
const RUN: u64 = 32767;

const SOF2: u8 = 0xc2;
const DHT: u8 = 0xc4;
const EOI: u8 = 0xd9;
const SOS: u8 = 0xda;
const DQT: u8 = 0xdb;
const DRI: u8 = 0xdd;
const COM: u8 = 0xfe;

/// The file as an eighth of each side needs it, or nothing when it is to be decoded as it is.
pub fn for_an_eighth(file: &[u8]) -> Option<Vec<u8>> {
    let mut kept = 0;
    let frame = walk(file, |part| kept += part.len())?;
    if kept > MAX_KEPT {
        return None;
    }
    let mut out = Vec::new();
    out.try_reserve_exact(kept + ADDED).ok()?;
    // The file can change between the two walks: what no longer fits is not written.
    let mut fits = true;
    walk(file, |part| {
        fits &= part.len() <= kept.saturating_sub(out.len());
        if fits {
            out.extend_from_slice(part);
        }
    })?;
    if !fits {
        return None;
    }
    frame.zeros(&mut out);
    Some(out)
}

#[derive(Clone, Copy)]
struct Part {
    id: u8,
    across: u8,
    down: u8,
    /// An eighth uses the first value of each of its blocks only.
    first_only: bool,
    /// For each of the 64 values of a block: the lowest bit sent so far, or none.
    sent: [Option<u8>; 64],
    left_out: bool,
}

const NO_PART: Part = Part { id: 0, across: 0, down: 0, first_only: false, sent: [None; 64], left_out: false };

struct Frame {
    width: u32,
    height: u32,
    parts: [Part; 4],
    count: usize,
}

/// Goes through the whole file and hands `keep` every piece that stays, the end marker not among
/// them. Nothing when the file is not understood completely or nothing would be left out.
fn walk(file: &[u8], mut keep: impl FnMut(&[u8])) -> Option<Frame> {
    keep(file.get(..2).filter(|start| *start == [0xff, 0xd8])?);
    let mut at = 2;
    let mut frame: Option<Frame> = None;
    let mut scans = 0;
    loop {
        let &[0xff, marker] = file.get(at..at + 2)? else { return None };
        if marker == EOI {
            break;
        }
        let length = u16::from_be_bytes(file.get(at + 2..at + 4)?.try_into().ok()?) as usize;
        let body = file.get(at + 4..(at + 2).checked_add(length)?)?;
        let segment = &file[at..at + 2 + length];
        at += segment.len();
        match marker {
            0xe0..=0xef | COM | DQT | DHT | DRI => keep(segment),
            SOF2 if frame.is_none() => {
                frame = Some(Frame::read(body)?);
                keep(segment);
            }
            SOS => {
                scans += 1;
                if scans > SCAN_LIMIT {
                    return None;
                }
                let data = &file[at..at + data_length(&file[at..])?];
                at += data.len();
                if !frame.as_mut()?.scan(body)? {
                    keep(segment);
                    keep(data);
                }
            }
            _ => return None,
        }
    }
    let frame = frame?;
    let parts = &frame.parts[..frame.count];
    let complete = parts.iter().all(|p| p.sent.iter().all(|bit| *bit == Some(0)));
    (complete && parts.iter().any(|p| p.left_out)).then_some(frame)
}

/// The length of a pass's data: up to the next marker that is not part of it.
fn data_length(data: &[u8]) -> Option<usize> {
    let mut at = 0;
    loop {
        let rest = data.get(at..)?;
        let found = unsafe { libc::memchr(rest.as_ptr().cast(), 0xff, rest.len()) };
        if found.is_null() {
            return None;
        }
        at += found as usize - rest.as_ptr() as usize;
        match data.get(at + 1)? {
            // A byte 0xff of the data, or a restart marker.
            0x00 | 0xd0..=0xd7 => at += 2,
            // Padding before a marker is not understood here.
            0xff => return None,
            _ => return Some(at),
        }
    }
}

impl Frame {
    fn read(body: &[u8]) -> Option<Frame> {
        let &[8, h1, h0, w1, w0, count, ref of @ ..] = body else { return None };
        let count = count as usize;
        let (width, height) = (u16::from_be_bytes([w1, w0]) as u32, u16::from_be_bytes([h1, h0]) as u32);
        if width == 0 || height == 0 || !(1..=4).contains(&count) || of.len() != count * 3 {
            return None;
        }
        let mut frame = Frame { width, height, parts: [NO_PART; 4], count };
        for (n, of) in of.chunks_exact(3).enumerate() {
            let (id, across, down) = (of[0], of[1] >> 4, of[1] & 15);
            if !(1..=4).contains(&across) || !(1..=4).contains(&down) || frame.parts[..n].iter().any(|p| p.id == id) {
                return None;
            }
            (frame.parts[n].id, frame.parts[n].across, frame.parts[n].down) = (id, across, down);
        }
        let (across, down) = frame.most();
        for part in &mut frame.parts[..count] {
            // libjpeg-turbo's own rule (jdmaster.c): a part stored at half the size or less of the
            // largest, both ways, is decoded from two values each way, and so needs its passes.
            part.first_only = across % (2 * part.across) != 0 || down % (2 * part.down) != 0;
        }
        Some(frame)
    }

    fn most(&self) -> (u8, u8) {
        let parts = &self.parts[..self.count];
        (parts.iter().map(|p| p.across).max().unwrap_or(1), parts.iter().map(|p| p.down).max().unwrap_or(1))
    }

    /// Takes a pass's header into account, and says whether the pass is left out. Nothing when the
    /// header is not one that may follow those before it.
    fn scan(&mut self, body: &[u8]) -> Option<bool> {
        let (&count, rest) = body.split_first()?;
        let count = count as usize;
        if !(1..=self.count).contains(&count) || rest.len() != count * 2 + 3 {
            return None;
        }
        let &[from, to, bits] = &rest[count * 2..] else { return None };
        let (before, low) = (bits >> 4, bits & 15);
        let range = if from == 0 { to == 0 } else { count == 1 && from <= to && to <= 63 };
        if !range || low > 13 || before != 0 && before != low + 1 {
            return None;
        }
        let mut out = false;
        let mut named = [false; 4];
        for of in rest[..count * 2].chunks_exact(2) {
            let n = self.parts[..self.count].iter().position(|p| p.id == of[0])?;
            if std::mem::replace(&mut named[n], true) {
                return None;
            }
            let part = &mut self.parts[n];
            if from > 0 && part.sent[0].is_none() {
                return None;
            }
            for sent in &mut part.sent[from as usize..=to as usize] {
                // A first pass has no bit before it; a later one brings the bit below the last.
                let follows = match *sent {
                    None => before == 0,
                    Some(bit) => before > 0 && bit == before,
                };
                if !follows {
                    return None;
                }
                *sent = Some(low);
            }
            if from > 0 && part.first_only {
                part.left_out = true;
                out = true;
            }
        }
        Some(out)
    }

    /// For each part whose passes were left out, one pass that says every value but the first of
    /// each block is zero, then the end marker.
    fn zeros(&self, out: &mut Vec<u8>) {
        // No restart markers from here on, and a table with one code, of one bit, that means "the
        // next 16384 blocks and the number in the 14 bits after it have nothing more".
        out.extend_from_slice(&[0xff, DRI, 0, 4, 0, 0]);
        out.extend_from_slice(&[0xff, DHT, 0, 20, 0x10, 1, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0xe0]);
        let (most_across, most_down) = self.most();
        for part in self.parts[..self.count].iter().filter(|p| p.left_out) {
            out.extend_from_slice(&[0xff, SOS, 0, 8, 1, part.id, 0, 1, 63, 0]);
            let blocks = |side: u32, own: u8, most: u8| ((side * own as u32).div_ceil(most as u32)).div_ceil(8) as u64;
            let blocks = blocks(self.width, part.across, most_across) * blocks(self.height, part.down, most_down);
            let (mut held, mut bits) = (0u32, 0);
            let mut put = |byte: u8| {
                out.push(byte);
                if byte == 0xff {
                    out.push(0);
                }
            };
            for _ in 0..blocks.div_ceil(RUN) {
                // The code, 0, then 14 ones: 32767 blocks. More than are left is as good.
                held = held << 15 | 0x3fff;
                bits += 15;
                while bits >= 8 {
                    bits -= 8;
                    put((held >> bits) as u8);
                }
            }
            if bits > 0 {
                put((held << (8 - bits)) as u8 | 0xff >> bits);
            }
        }
        out.extend_from_slice(&[0xff, EOI]);
    }
}

#[cfg(test)]
mod tests;
