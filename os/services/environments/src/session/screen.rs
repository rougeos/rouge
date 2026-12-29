//! What of a session comes back to a window that attaches: the program's own
//! output, kept as it was written and not as a picture of the screen, so that
//! the window's terminal reads again what it would have read, with every
//! colour, letter and mode it knows.
//!
//! Output is kept in whole sequences. Left out: what would make a terminal
//! answer (and so type into the program), and what would act again (the
//! clipboard, a notification, the bell). The full-screen (alternate) screen is
//! kept apart, so that an editor that draws for hours takes nothing of the
//! history. Where the oldest output is cut off, what it had set is set again.

use std::collections::{BTreeMap, VecDeque};

/// Output of the normal screen that is kept, history included.
pub const HISTORY: usize = 4 << 20;
/// Output of the full-screen (alternate) screen that is kept.
pub const FULL: usize = 1 << 20;
/// The longest sequence that is waited for; a longer one is not kept.
const SEQUENCE: usize = 64 << 10;
/// A cut goes on this far to reach the start of a line.
const LINE: usize = 4 << 10;
/// The private modes that are remembered where output is cut off, at most.
const MODES: usize = 64;

/// What the first bytes are.
struct Token {
    length: usize,
    /// A control string that has not ended: what comes until it does is its.
    string: bool,
}

/// The length of a control string from `from`, its end included. `None`: it has
/// not ended.
fn string_end(bytes: &[u8], from: usize, bel: bool) -> Option<usize> {
    let mut i = from;
    while i < bytes.len() {
        match bytes[i] {
            0x07 if bel => return Some(i + 1),
            0x18 | 0x1a => return Some(i + 1),
            // ESC \ ends it; any other ESC breaks it off, and begins anew.
            0x1b => return bytes.get(i + 1).map(|&n| if n == b'\\' { i + 2 } else { i }),
            _ => i += 1,
        }
    }
    None
}

/// The first sequence or run of text. `None`: not all of it is there.
fn token(bytes: &[u8]) -> Option<Token> {
    let whole = |length| Some(Token { length, string: false });
    let first = *bytes.first()?;
    if first == 0x1b {
        return match *bytes.get(1)? {
            b'[' => {
                // A terminal carries out a control that stands inside one and
                // goes on with it, so it is part of it.
                let part = |b: u8| (0x20..=0x3f).contains(&b) || b < 0x20 && !matches!(b, 0x18 | 0x1a | 0x1b);
                let end = bytes[2..].iter().position(|&b| !part(b));
                let i = 2 + end?;
                // A byte that cannot be its last breaks it off.
                whole(if (0x40..=0x7e).contains(&bytes[i]) { i + 1 } else { i })
            }
            c @ (b']' | b'P' | b'X' | b'^' | b'_') => match string_end(bytes, 2, c == b']') {
                Some(length) => whole(length),
                None => Some(Token { length: bytes.len(), string: true }),
            },
            0x20..=0x2f => {
                let end = bytes[2..].iter().position(|b| !(0x20..=0x2f).contains(b));
                whole(3 + end?)
            }
            0x1b => whole(1),
            _ => whole(2),
        };
    }
    if first < 0x20 || first == 0x7f {
        return whole(1);
    }
    // Text, up to the next control, without a letter that is half there.
    let end = bytes.iter().position(|&b| b < 0x20 || b == 0x7f);
    let mut length = end.unwrap_or(bytes.len());
    if end.is_none() {
        for back in 1..=length.min(3) {
            let byte = bytes[length - back];
            if byte & 0xc0 != 0x80 {
                let needs = match byte {
                    0xc0..=0xdf => 2,
                    0xe0..=0xef => 3,
                    0xf0..=0xf7 => 4,
                    _ => 1,
                };
                if needs > back {
                    length -= back;
                }
                break;
            }
        }
    }
    (length > 0).then_some(Token { length, string: false })
}

/// The parts of a CSI sequence: its parameters, with a prefix such as `?`, and
/// its last byte with what stands before it.
fn csi(token: &[u8]) -> Option<(&[u8], &[u8], u8)> {
    let body = token.strip_prefix(b"\x1b[")?;
    let (&last, body) = body.split_last()?;
    let cut = body.iter().position(|b| (0x20..=0x2f).contains(b)).unwrap_or(body.len());
    (0x40..=0x7e).contains(&last).then_some((&body[..cut], &body[cut..], last))
}

fn numbers(params: &[u8]) -> impl Iterator<Item = u32> {
    params
        .split(|&b| b == b';')
        .map(|n| std::str::from_utf8(n).ok().and_then(|n| n.parse().ok()).unwrap_or(0))
}

/// Whether a terminal would answer this, or do something once more.
fn is_left_out(token: &[u8]) -> bool {
    // As a terminal reads it: without the controls inside.
    if let Some(body) = token.strip_prefix(b"\x1b[").or_else(|| token.strip_prefix(b"\x1b]"))
        && body.iter().any(|&b| b < 0x20 && !matches!(b, 0x07 | 0x1b))
    {
        let mut plain = token[..2].to_vec();
        plain.extend(body.iter().filter(|&&b| b >= 0x20 || matches!(b, 0x07 | 0x1b)));
        return is_left_out(&plain);
    }
    if matches!(token, [0x05] | [0x07] | b"\x1bZ") {
        return true;
    }
    if let Some((params, between, last)) = csi(token) {
        return match last {
            b'c' | b'x' => true,
            // `CSI > n` with `>` sets a mode of the keyboard.
            b'n' => !params.starts_with(b">"),
            b'p' => between == b"$",
            b'u' => params.starts_with(b"?"),
            b'q' => params.starts_with(b">"),
            b't' => matches!(numbers(params).next(), Some(11 | 13..=16 | 18..=21)),
            _ => false,
        };
    }
    if let Some(text) = token.strip_prefix(b"\x1b]") {
        let text = text.strip_suffix(b"\x07").or_else(|| text.strip_suffix(b"\x1b\\")).unwrap_or(text);
        let mut fields = text.split(|&b| b == b';');
        let number = fields.next().unwrap_or_default();
        return matches!(numbers(number).next(), Some(52 | 9 | 99 | 777)) || fields.any(|f| f == b"?");
    }
    token.starts_with(b"\x1bP$q") || token.starts_with(b"\x1bP+q")
}

/// A private mode that enters or leaves the full screen.
fn is_screen(mode: u32) -> bool {
    matches!(mode, 47 | 1047 | 1049)
}

/// What output that was cut off had set.
#[derive(Default)]
struct Set {
    modes: BTreeMap<u32, bool>,
    region: Vec<u8>,
    colours: Vec<u8>,
    lines: Vec<u8>,
    keypad: Vec<u8>,
}

impl Set {
    fn take(&mut self, token: &[u8]) {
        match token {
            b"\x1bc" => *self = Set::default(),
            b"\x1b=" | b"\x1b>" => self.keypad = token.to_vec(),
            [0x1b, b'(', _] => self.lines = token.to_vec(),
            _ => {}
        }
        let Some((params, between, last)) = csi(token) else { return };
        if !between.is_empty() {
            return;
        }
        match (params.strip_prefix(b"?"), last) {
            (Some(modes), b'h' | b'l') => {
                // A screen is not entered or left again where output was cut.
                for mode in numbers(modes).filter(|&mode| !is_screen(mode)) {
                    if self.modes.len() < MODES || self.modes.contains_key(&mode) {
                        self.modes.insert(mode, last == b'h');
                    }
                }
            }
            (None, b'r') => self.region = token.to_vec(),
            (None, b'm') => {
                // All reset: what came before counts no more.
                if params.is_empty() || params == b"0" || params.starts_with(b"0;") || self.colours.len() > 1024 {
                    self.colours.clear();
                }
                if !(params.is_empty() || params == b"0") {
                    self.colours.extend_from_slice(token);
                }
            }
            _ => {}
        }
    }

    fn again(&self, out: &mut Vec<u8>) {
        for (mode, on) in &self.modes {
            out.extend_from_slice(format!("\x1b[?{mode}{}", if *on { 'h' } else { 'l' }).as_bytes());
        }
        // Setting a region moves the cursor, so it is put back.
        if !self.region.is_empty() {
            out.extend_from_slice(b"\x1b7");
            out.extend_from_slice(&self.region);
            out.extend_from_slice(b"\x1b8");
        }
        for part in [&self.colours, &self.lines, &self.keypad] {
            out.extend_from_slice(part);
        }
    }
}

/// Output in whole sequences, the oldest cut off beyond `most`.
struct Kept {
    bytes: VecDeque<u8>,
    most: usize,
    cut: Set,
    is_cut: bool,
}

impl Kept {
    fn new(most: usize) -> Kept {
        Kept { bytes: VecDeque::new(), most, cut: Set::default(), is_cut: false }
    }

    fn push(&mut self, token: &[u8]) {
        self.bytes.extend(token);
        // An eighth over, then cut back, so that a cut is not made at every
        // line.
        if self.bytes.len() > self.most + self.most / 8 {
            self.trim();
        }
    }

    fn trim(&mut self) {
        let excess = self.bytes.len() - self.most;
        let bytes = self.bytes.make_contiguous();
        // At the start of a line, where there is one a little further on.
        let near = &bytes[excess..bytes.len().min(excess + LINE)];
        let goal = excess + near.iter().position(|&b| b == b'\n').map_or(0, |i| i + 1);
        let mut at = 0;
        while at < goal {
            // What is kept is whole sequences, so there is always one.
            let mut length = token(&bytes[at..]).map_or(bytes.len() - at, |t| t.length);
            // Text may be cut between any two letters, and text with no
            // control in it is one long run.
            if bytes[at] >= 0x20 && at + length > goal {
                let mut end = goal;
                while end < at + length && bytes[end] & 0xc0 == 0x80 {
                    end += 1;
                }
                length = end - at;
            }
            self.cut.take(&bytes[at..at + length]);
            at += length;
        }
        self.bytes.drain(..at);
        self.is_cut = true;
    }

    fn replay(&self, out: &mut Vec<u8>) {
        self.cut.again(out);
        let (a, b) = self.bytes.as_slices();
        out.extend_from_slice(a);
        out.extend_from_slice(b);
    }
}

pub struct Screen {
    history: Kept,
    full: usize,
    /// The full screen, while it is shown, and the sequence that entered it.
    other: Option<(Vec<u8>, Kept)>,
    /// What has come of a sequence that is not all there.
    half: Vec<u8>,
    /// Inside a control string that is too long to keep.
    skipping: bool,
}

impl Screen {
    pub fn new(history: usize, full: usize) -> Screen {
        Screen { history: Kept::new(history), full, other: None, half: Vec::new(), skipping: false }
    }

    pub fn push(&mut self, output: &[u8]) {
        let mut bytes = std::mem::take(&mut self.half);
        bytes.extend_from_slice(output);
        let mut at = 0;
        while at < bytes.len() {
            let rest = &bytes[at..];
            if self.skipping {
                match rest.iter().position(|&b| matches!(b, 0x07 | 0x18 | 0x1a | 0x1b)) {
                    Some(i) if rest[i] != 0x1b => at += i + 1,
                    Some(i) if i + 1 == rest.len() => {
                        at += i;
                        break;
                    }
                    Some(i) => at += i + if rest[i + 1] == b'\\' { 2 } else { 0 },
                    None => {
                        at = bytes.len();
                        continue;
                    }
                }
                self.skipping = false;
                continue;
            }
            let Some(next) = token(rest) else { break };
            if next.string {
                break;
            }
            self.keep(&rest[..next.length]);
            at += next.length;
        }
        let rest = &bytes[at..];
        if rest.len() > SEQUENCE {
            self.skipping = true;
        } else {
            self.half = rest.to_vec();
        }
    }

    fn keep(&mut self, token: &[u8]) {
        if is_left_out(token) {
            return;
        }
        let mode = csi(token)
            .filter(|(_, between, last)| between.is_empty() && matches!(last, b'h' | b'l'))
            .and_then(|(params, _, last)| Some((params.strip_prefix(b"?")?, last == b'h')));
        if let Some((params, on)) = mode {
            if numbers(params).any(is_screen) {
                if on {
                    self.other = Some((token.to_vec(), Kept::new(self.full)));
                } else {
                    // The entry and the leave stay in the history, with no
                    // drawing between them: a terminal saves its cursor at the
                    // one, and a program may leave once more to go back there.
                    if let Some((entered, _)) = self.other.take() {
                        self.history.push(&entered);
                    }
                    self.history.push(token);
                }
            } else {
                // A mode holds on either screen.
                self.history.push(token);
                if let Some((_, other)) = &mut self.other {
                    other.push(token);
                }
            }
            return;
        }
        if token == b"\x1bc" {
            self.other = None;
        }
        match &mut self.other {
            Some((_, other)) => other.push(token),
            None => self.history.push(token),
        }
    }

    /// What a window's terminal is given: at most a little more than the two
    /// limits together.
    pub fn replay(&self) -> Vec<u8> {
        let mut out = Vec::new();
        self.history.replay(&mut out);
        if let Some((entered, other)) = &self.other {
            out.extend_from_slice(entered);
            other.replay(&mut out);
        }
        out.extend_from_slice(&self.half);
        out
    }

    /// The full screen's oldest drawing is gone: its program is to draw anew.
    pub fn needs_redraw(&self) -> bool {
        self.other.as_ref().is_some_and(|(_, other)| other.is_cut)
    }
}

#[cfg(test)]
mod tests;
