//! The frames between a window and a session's holder, which the helper passes
//! on: 1 byte kind, 4 bytes length (little-endian, at most 1 MiB), the payload
//! (com.rougeos.Environments.varlink, `Attach`). Used by the holder and by the
//! helper; each takes only some kinds from each side.

/// From a window: input for the program.
pub const INPUT: u8 = 0;
/// To a window: the program's output, or the replay of it.
pub const OUTPUT: u8 = 1;
/// From a window: the size it wants (u16 rows, u16 columns).
pub const SIZE: u8 = 2;
/// From a window: it goes; the session stays.
pub const DETACH: u8 = 3;
/// To a window: the program ended (u32 wait status).
pub const ENDED: u8 = 4;
/// To a window: the size in force (u16 rows, u16 columns).
pub const IN_FORCE: u8 = 5;
/// To a window: the replay ends here.
pub const REPLAYED: u8 = 6;
/// Helper and holder only: asked with no payload, answered with JSON.
pub const INFO: u8 = 7;
/// Helper and holder only: end the session.
pub const END: u8 = 8;
/// Helper and holder only: become a window of this size (u16 rows, u16 columns).
pub const ATTACH: u8 = 9;
/// Helper and holder only: as `ATTACH`, for a window that takes the sizes in
/// the replay. A holder from before it closes the connection, and the helper
/// then asks with `ATTACH`.
pub const ATTACH_SIZED: u8 = 10;

pub const MAX: usize = 1 << 20;
const HEAD: usize = 5;

/// One frame at the end of `out`. `payload` is at most `MAX`.
pub fn put(out: &mut Vec<u8>, kind: u8, payload: &[u8]) {
    debug_assert!(payload.len() <= MAX);
    out.push(kind);
    out.extend_from_slice(&(payload.len() as u32).to_le_bytes());
    out.extend_from_slice(payload);
}

pub fn size(rows: u16, columns: u16) -> [u8; 4] {
    let [a, b] = rows.to_le_bytes();
    let [c, d] = columns.to_le_bytes();
    [a, b, c, d]
}

/// A size of a frame, if it is one a terminal can have.
pub fn read_size(payload: &[u8]) -> Option<(u16, u16)> {
    let [a, b, c, d] = payload.try_into().ok()?;
    let (rows, columns) = (u16::from_le_bytes([a, b]), u16::from_le_bytes([c, d]));
    (rows > 0 && columns > 0).then_some((rows, columns))
}

/// The longest payload that is held whole. Only input may be longer (up to
/// `MAX`), and is handed on in pieces of this, which mean the same: what a
/// reader holds is then never more than a piece and what was last pushed.
const PIECE: usize = 1 << 16;

/// Frames out of bytes as they come.
#[derive(Default)]
pub struct Reader {
    bytes: Vec<u8>,
    /// What is still to come of an input that is handed on in pieces.
    left: usize,
}

impl Reader {
    pub fn push(&mut self, bytes: &[u8]) {
        self.bytes.extend_from_slice(bytes);
    }

    /// Whether what comes next is input.
    pub fn is_input(&self) -> bool {
        self.left > 0 || self.bytes.first() == Some(&INPUT)
    }

    /// The next frame, or the next piece of an input. An error: one longer
    /// than allowed, after which nothing can be read.
    pub fn next(&mut self) -> Result<Option<(u8, Vec<u8>)>, ()> {
        if self.left == 0 {
            let Some(head) = self.bytes.get(..HEAD) else {
                return Ok(None);
            };
            let (kind, length) = (head[0], u32::from_le_bytes([head[1], head[2], head[3], head[4]]) as usize);
            if length > if kind == INPUT { MAX } else { PIECE } {
                return Err(());
            }
            if length <= PIECE {
                if self.bytes.len() < HEAD + length {
                    return Ok(None);
                }
                let payload = self.bytes[HEAD..HEAD + length].to_vec();
                self.bytes.drain(..HEAD + length);
                return Ok(Some((kind, payload)));
            }
            self.bytes.drain(..HEAD);
            self.left = length;
        }
        let n = self.left.min(PIECE);
        if self.bytes.len() < n {
            return Ok(None);
        }
        self.left -= n;
        Ok(Some((INPUT, self.bytes.drain(..n).collect())))
    }
}
