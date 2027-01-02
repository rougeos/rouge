//! What of a session comes back to a window that attaches: the program's own
//! output, kept as it was written and not as a picture of the screen, so that
//! the window's terminal reads again what it would have read, with every
//! colour, letter and mode it knows.
//!
//! Output is read as a terminal reads it (the states of a VT500), and what is
//! kept is written again in one plain form. Only what is known to draw, to move
//! the cursor, or to set a mode, a style, a title or a link is written; all the
//! rest is left out: a list of what is allowed, so that what nobody here has
//! heard of does nothing. The list is xterm's "Control Sequences", as far as
//! our candidate terminal engine (libghostty) reads them too.
//!
//! The full-screen (alternate) screen is kept apart, so that an editor that
//! draws for hours takes nothing of the history. Where the oldest output is cut
//! off, what it had set is set again.
//!
//! What a program says of itself (OSC 7501, OSC 9;4) stays at its place too, so
//! that the window's terminal comes to the state of one that was there all
//! along.
//!
//! The sizes of the terminal are kept in order with the output, as marks, for
//! a window that reads the output again at the widths it was written for.

use std::collections::{BTreeMap, VecDeque};

/// Output of the normal screen that is kept, history included.
pub const HISTORY: usize = 4 << 20;
/// Output of the full-screen (alternate) screen that is kept.
pub const FULL: usize = 1 << 20;
/// The longest string (a title, a link) that is read; a longer one is left out.
const STRING: usize = 64 << 10;
/// The longest sequence of any other kind, all of it.
const SEQUENCE: usize = 256;
/// A cut goes on this far to reach the start of a line.
const LINE: usize = 4 << 10;
/// Changes of size that are kept for the normal screen, and for the full one.
/// Each makes a window reflow all it has (1 to 1.4 ms with 10,000 lines), and
/// they take nothing of the output's room. Dragging a window's corner makes
/// about four (T2916).
pub const MARKS: usize = 512;
/// Status records (OSC 7501) that are said again; the oldest goes.
const RECORDS: usize = 16;
/// Status commands at the end of the output that a newer one can replace.
const RUN: usize = 32;

/// Rows and columns.
pub type Size = (u16, u16);

/// Where a terminal is in what it reads.
#[derive(Default, Clone, Copy, PartialEq)]
enum State {
    #[default]
    Ground,
    /// After ESC, and the intermediate bytes that may follow it.
    Escape,
    Csi,
    /// An operating system command (OSC).
    Osc,
    /// A control string that is left out whole: DCS, SOS, PM, APC.
    Dropped,
}

/// Reads output however it is cut into pieces, and hands on what is kept: text,
/// a control, or one whole sequence, each complete in itself, so that nothing
/// left out can join what stands around it.
#[derive(Default)]
struct Reader {
    state: State,
    /// What has come of the sequence, from its ESC on.
    sequence: Vec<u8>,
    /// What has come of the string of an OSC.
    string: String,
    /// The string has met the ESC that may end it.
    has_string: bool,
    /// The sequence is to be left out, whatever it ends in.
    is_refused: bool,
    /// The first bytes of a letter that is not all there.
    letter: Vec<u8>,
}

impl Reader {
    fn read(&mut self, output: &[u8], keep: &mut impl FnMut(&[u8])) {
        let mut joined = std::mem::take(&mut self.letter);
        let bytes = if joined.is_empty() {
            output
        } else {
            joined.extend_from_slice(output);
            &joined
        };
        let half = (1..=bytes.len().min(3)).find(|&n| {
            let end = std::str::from_utf8(&bytes[bytes.len() - n..]);
            end.is_err_and(|e| e.valid_up_to() == 0 && e.error_len().is_none())
        });
        let (bytes, half) = bytes.split_at(bytes.len() - half.unwrap_or(0));
        for chunk in bytes.utf8_chunks() {
            self.letters(chunk.valid(), keep);
            // A byte that is no letter: a terminal shows U+FFFD. A C1 control
            // as one byte is that too in UTF-8.
            if !chunk.invalid().is_empty() {
                self.letters("\u{fffd}", keep);
            }
        }
        self.letter = half.to_vec();
    }

    fn letters(&mut self, mut text: &str, keep: &mut impl FnMut(&[u8])) {
        while !text.is_empty() {
            if self.state == State::Ground {
                // Most sequences are whole, with nothing to take out of them.
                if let Some(end) = whole(text.as_bytes()) {
                    control(&text.as_bytes()[..end], keep);
                    text = &text[end..];
                    continue;
                }
                // Text up to the next control is handed on as it is.
                let bytes = text.as_bytes();
                let is_control = |(i, &b): (usize, &u8)| b < 0x20 || b == 0x7f || b == 0xc2 && bytes[i + 1] < 0xa0;
                let end = bytes.iter().enumerate().position(is_control).unwrap_or(bytes.len());
                if end > 0 {
                    keep(&bytes[..end]);
                    text = &text[end..];
                    continue;
                }
            }
            let mut rest = text.chars();
            let Some(c) = rest.next() else { break };
            text = rest.as_str();
            self.one(c, keep);
        }
    }

    fn begin(&mut self, state: State) {
        self.state = state;
        self.sequence.clear();
        match state {
            State::Escape => self.sequence.push(0x1b),
            State::Csi => self.sequence.extend_from_slice(b"\x1b["),
            _ => {}
        }
        self.is_refused = false;
        self.has_string &= state == State::Escape;
    }

    /// One letter or control, where it is not plain text.
    fn one(&mut self, c: char, keep: &mut impl FnMut(&[u8])) {
        match (self.state, c) {
            // These count wherever they stand.
            (_, '\x18' | '\x1a') => self.begin(State::Ground),
            (state, '\x1b') => {
                let is_string = state == State::Osc && !self.is_refused;
                self.begin(State::Escape);
                self.has_string = is_string;
            }
            // The C1 controls that begin a sequence are read with it, and it is
            // left out; the others, the end of a string among them, are left
            // out themselves.
            (_, '\u{80}'..='\u{9f}') => {
                self.begin(match c {
                    '\u{9b}' => State::Csi,
                    '\u{9d}' => State::Osc,
                    '\u{90}' | '\u{98}' | '\u{9e}' | '\u{9f}' => State::Dropped,
                    _ => State::Ground,
                });
                self.is_refused = true;
                self.string.clear();
            }
            (State::Osc, '\x07') => {
                self.command(keep);
                self.begin(State::Ground);
            }
            (State::Osc, ' '..='~' | '\u{a0}'..) => {
                if self.string.len() + c.len_utf8() <= STRING {
                    self.string.push(c);
                } else {
                    self.is_refused = true;
                }
            }
            (State::Osc | State::Dropped, _) => {}
            // A control inside a sequence is carried out at once.
            (_, '\0'..='\x1f') => {
                // BS, HT, LF, VT, FF, CR, SO, SI. Not the bell, not ENQ
                // (which is answered).
                if ('\x08'..='\x0f').contains(&c) {
                    keep(&[c as u8]);
                }
            }
            // Text in Ground does not come here.
            (_, '\x7f') | (State::Ground, _) => {}
            (State::Escape, ' '..='/') => self.collect(c),
            (State::Escape, '0'..='~') => self.escape(c as u8, keep),
            (State::Csi, ' '..='?') => self.collect(c),
            (State::Csi, '@'..='~') => {
                if !self.is_refused {
                    self.sequence.push(c as u8);
                    control(&self.sequence, keep);
                }
                self.begin(State::Ground);
            }
            // A letter that is no part of a sequence spoils it.
            (State::Escape | State::Csi, _) => self.is_refused = true,
        }
    }

    fn collect(&mut self, c: char) {
        // Room is left for the byte that ends it.
        if self.sequence.len() + 1 < SEQUENCE {
            self.sequence.push(c as u8);
        } else {
            self.is_refused = true;
        }
    }

    fn escape(&mut self, last: u8, keep: &mut impl FnMut(&[u8])) {
        let between = &self.sequence[1..];
        if between.is_empty() {
            let next = match last {
                b'[' => Some(State::Csi),
                b']' => Some(State::Osc),
                b'P' | b'X' | b'^' | b'_' => Some(State::Dropped),
                _ => None,
            };
            if let Some(next) = next {
                self.begin(next);
                self.string.clear();
                return;
            }
            if last == b'\\' && self.has_string {
                self.command(keep);
            }
        }
        let is_known = match self.sequence[1..] {
            // Cursor saved and restored; keypad; index, next line, set a tab,
            // reverse index; full reset; the character sets G2 and G3 shifted
            // in.
            [] => b"78=>DEHMcno".contains(&last),
            // Double width and height lines, and the alignment test's screen.
            [b'#'] => b"34568".contains(&last),
            // Which character set G0 to G3 are: line drawing is one.
            [b'(' | b')' | b'*' | b'+'] => last.is_ascii_alphanumeric() || b"<=>".contains(&last),
            _ => false,
        };
        if is_known && !self.is_refused {
            self.sequence.push(last);
            keep(&self.sequence);
        }
        self.begin(State::Ground);
    }

    /// An OSC has ended as it should.
    fn command(&mut self, keep: &mut impl FnMut(&[u8])) {
        if !self.is_refused
            && let Some(command) = command(&self.string)
        {
            keep(command.as_bytes());
        }
        self.string.clear();
        self.has_string = false;
    }
}

/// A private mode that only changes how the screen is drawn, or what the
/// terminal sends when the person does something. Left out, among others: 3 and
/// 40 (they resize the window), 2048 (answered with the size at once), 5522
/// (the clipboard), 9001.
fn is_known_mode(mode: u32) -> bool {
    matches!(
        mode,
        // Cursor keys, reverse screen, origin, wrapping, X10 mouse, cursor
        // blinking and shown, reverse wrapping.
        1 | 5 | 6 | 7 | 9 | 12 | 25 | 45
        // The full screen and its saved cursor.
        | 47 | 1047 | 1048 | 1049
        // Keypad, backarrow key, left and right margins.
        | 66 | 67 | 69
        // Mouse, focus, how both are told, and the wheel on the full screen.
        | 1000 | 1002..=1007 | 1015 | 1016
        // What the keys send with NumLock and Alt, and wrapping back.
        | 1035 | 1036 | 1039 | 1045
        // Bracketed paste, drawing held back, letters' widths, being told of a
        // change to dark or light.
        | 2004 | 2026 | 2027 | 2031
    )
}

/// How long the CSI sequence is that `bytes` begin with, where all of it is
/// there and nothing that is no part of it stands inside.
fn whole(bytes: &[u8]) -> Option<usize> {
    let body = bytes.strip_prefix(b"\x1b[")?;
    let end = body.iter().take(SEQUENCE - 2).position(|b| !(0x20..=0x3f).contains(b))?;
    (0x40..=0x7e).contains(&body[end]).then_some(end + 3)
}

/// Hands on a CSI sequence, if it is a known one.
fn control(sequence: &[u8], keep: &mut impl FnMut(&[u8])) {
    let Some((&last, body)) = sequence[2..].split_last() else { return };
    let (prefix, rest) = match body.split_first() {
        Some((&p @ b'<'..=b'?', rest)) => (Some(p), rest),
        _ => (None, body),
    };
    // Numbers and what parts them, then the intermediates. Colons are for
    // colours and underlines only.
    let is_styled = last == b'm' && prefix.is_none();
    let is_param = |&b: &u8| b.is_ascii_digit() || b == b';' || b == b':' && is_styled;
    let cut = rest.iter().position(|b| !is_param(b)).unwrap_or(rest.len());
    let (params, between) = rest.split_at(cut);
    if between.iter().any(|&b| b >= b'0') {
        return;
    }
    // Modes are written one by one, so that each is judged by itself.
    if matches!(last, b'h' | b'l') && between.is_empty() {
        for mode in numbers(params) {
            let known = match prefix {
                Some(b'?') => is_known_mode(mode),
                // Insert, and new line for line feed.
                None => matches!(mode, 4 | 20),
                _ => false,
            };
            if known {
                let prefix = if prefix.is_some() { "?" } else { "" };
                keep(format!("\x1b[{prefix}{mode}{}", char::from(last)).as_bytes());
            }
        }
        return;
    }
    let is_known = match (prefix, between) {
        (None, []) => match last {
            // Insert, move, erase, delete, scroll, repeat, tabs, margins,
            // styles, cursor saved.
            b'@'..=b'M' | b'P' | b'S' | b'X' | b'Z' | b'`' | b'a' | b'b' | b'd' | b'e' | b'f' | b'g' => true,
            b'j' | b'k' | b'm' | b'r' | b's' => true,
            // With more numbers it asks to follow the mouse.
            b'T' => !params.contains(&b';'),
            b'u' => params.is_empty(),
            // The title put away and taken back; all else of `t` is about the
            // window or asks about it.
            b't' => matches!(numbers(params).next(), Some(22 | 23)),
            _ => false,
        },
        // Selective erase.
        (Some(b'?'), []) => matches!(last, b'J' | b'K'),
        // How keys are sent: xterm's modifyOtherKeys, kitty's keyboard.
        (Some(b'>'), []) => matches!(last, b'm' | b'n' | b'u'),
        (Some(b'<' | b'='), []) => last == b'u',
        // The cursor's shape; soft reset.
        (None, b" ") => last == b'q',
        (None, b"!") => last == b'p' && params.is_empty(),
        _ => false,
    };
    if is_known {
        keep(sequence);
    }
}

/// A report of a program's status (OSC 7501), written again from its parts as
/// the terminal library reads them; nothing where it would take nothing.
fn report(body: &str) -> Option<String> {
    let is_name = |b: u8| b.is_ascii_alphanumeric() || b"_.+-".contains(&b);
    let pairs = || body.split(':').filter_map(|p| p.split_once('=')).map(|(k, v)| (k.trim_matches(' '), v.trim_matches(' ')));
    // One part over its limit, or an id that is none, spoils the whole report.
    let is_id = |id: &str| {
        let is_part = |p: &str| (1..=32).contains(&p.len()) && p.bytes().all(is_name);
        id.len() <= 128 && id.split('/').count() <= 8 && id.split('/').all(is_part)
    };
    let is_within = |(key, v): (&str, &str)| {
        key.len() <= 16
            && match key {
                "id" => is_id(v),
                "app" => v.len() <= 32,
                "title" => v.len() <= 256,
                "msg" => v.len() <= 2732,
                _ => true,
            }
    };
    // The longest body the library reads.
    if body.len() > 4087 || !pairs().all(is_within) {
        return None;
    }
    let is_value = |v: &str| v.bytes().all(|b| is_name(b) || b",/=".contains(&b));
    let last = |key: &str| pairs().rfind(|&(k, v)| k == key && is_value(v)).map(|p| p.1);
    let state = last("state").filter(|s| ["idle", "working", "done", "blocked", "error", "clear"].contains(s))?;
    for (key, most) in [("title", 192), ("msg", 2048)] {
        if last(key).is_some_and(|v| !is_text(v, most)) {
            return None;
        }
    }
    let percent = |v: &str| v.parse::<u8>().ok().filter(|&n| n <= 100 && v.bytes().all(|b| b.is_ascii_digit()));
    let progress = last("progress").filter(|_| matches!(state, "working" | "blocked")).and_then(percent);
    let progress = progress.map(|n| n.to_string());
    let parts = [
        ("id", last("id")),
        ("kind", last("kind").filter(|k| state == "blocked" && ["permission", "question", "auth"].contains(k))),
        ("progress", progress.as_deref()),
        ("app", last("app").filter(|v| !v.is_empty() && v.bytes().all(is_name))),
        ("title", last("title").filter(|v| !v.is_empty())),
        ("msg", last("msg").filter(|v| !v.is_empty())),
    ];
    let parts: String = parts.iter().filter_map(|(key, v)| v.map(|v| format!(":{key}={v}"))).collect();
    Some(format!("\x1b]7501;state={state}{parts}\x1b\\"))
}

/// Whether this is base64 of text with no control in it, of `most` bytes at
/// the most: what a title or a message has to be.
fn is_text(encoded: &str, most: usize) -> bool {
    let data = encoded.trim_end_matches('=');
    let padding = encoded.len() - data.len();
    if data.len() % 4 == 1 || padding > 0 && (padding > 2 || !encoded.len().is_multiple_of(4)) {
        return false;
    }
    let (mut bits, mut count, mut text) = (0u32, 0, Vec::new());
    for b in data.bytes() {
        let six = match b {
            b'A'..=b'Z' => b - b'A',
            b'a'..=b'z' => b - b'a' + 26,
            b'0'..=b'9' => b - b'0' + 52,
            b'+' => 62,
            b'/' => 63,
            _ => return false,
        };
        (bits, count) = (bits << 6 | u32::from(six), count + 6);
        if count >= 8 {
            count -= 8;
            text.push((bits >> count) as u8);
        }
    }
    let is_plain = std::str::from_utf8(&text).is_ok_and(|t| !t.chars().any(char::is_control));
    bits & ((1 << count) - 1) == 0 && text.len() <= most && is_plain
}

/// Progress (OSC 9;4) written again; `rest` is what follows the 9.
fn progress(rest: &str) -> Option<String> {
    let mut parts = rest.split(';');
    parts.next().filter(|&p| p == "4")?;
    let state = parts.next().filter(|s| matches!(*s, "0" | "1" | "2" | "3" | "4"))?;
    let value = parts.next().unwrap_or("");
    if parts.next().is_some() || !value.bytes().all(|b| b.is_ascii_digit()) {
        return None;
    }
    let value = value.parse::<u64>().ok().filter(|_| matches!(state, "1" | "2" | "4"));
    let value = value.map_or(String::new(), |v| format!(";{}", v.min(100)));
    Some(format!("\x1b]9;4;{state}{value}\x1b\\"))
}

/// What a status command that was written again speaks of (a record's id, or
/// `;` for the progress), and whether it takes that away.
fn said(token: &[u8]) -> Option<(&[u8], bool)> {
    if token.starts_with(b"\x1b]9;4;") {
        return Some((b";", false));
    }
    let body = token.strip_prefix(b"\x1b]7501;state=")?.strip_suffix(b"\x1b\\")?;
    let mut parts = body.split(|&b| b == b':');
    let is_clear = parts.next() == Some(b"clear");
    Some((parts.find_map(|p| p.strip_prefix(b"id=")).unwrap_or_default(), is_clear))
}

/// An OSC written again, if it is a known one. Its questions have `?` where a
/// colour stands.
fn command(string: &str) -> Option<String> {
    let (number, rest) = match string.split_once(';') {
        Some((number, rest)) => (number, Some(rest)),
        None => (string, None),
    };
    if !number.bytes().all(|b| b.is_ascii_digit()) {
        return None;
    }
    // Only as the library reads them: no leading zero.
    if string.starts_with("9;") {
        return progress(rest?);
    }
    if let Some(body) = string.strip_prefix("7501;") {
        return report(body);
    }
    let number: u32 = number.parse().ok()?;
    let is_colour = |c: &str| !c.is_empty() && c.bytes().all(|b| b.is_ascii_alphanumeric() || b" #:/.,_-".contains(&b));
    let is_known = match number {
        // Title and icon name; working folder; link; the shell's marks of
        // prompt and command.
        0..=2 | 7 | 8 | 133 => rest.is_some(),
        // The palette (number and colour, in pairs), and the colours of text,
        // background, cursor and selection.
        4 | 10..=19 => rest.is_some_and(|rest| rest.split(';').all(is_colour)),
        // Those colours put back.
        104 | 110..=119 => rest.is_none_or(|rest| rest.split(';').all(|f| f.is_empty() || is_colour(f))),
        _ => false,
    };
    is_known.then(|| match rest {
        Some(rest) => format!("\x1b]{number};{rest}\x1b\\"),
        None => format!("\x1b]{number}\x1b\\"),
    })
}

/// How long the first run of text, control or sequence is, in what the reader
/// wrote.
fn length(kept: &[u8]) -> usize {
    let to = |from: usize, is_end: fn(u8) -> bool| {
        kept.iter().skip(from).position(|&b| is_end(b)).map_or(kept.len(), |i| from + i)
    };
    match kept {
        [0x1b, b'[', ..] => to(2, |b| (0x40..=0x7e).contains(&b)) + 1,
        [0x1b, b']', ..] => to(2, |b| b == 0x1b) + 2,
        [0x1b, ..] => to(1, |b| b >= 0x30) + 1,
        [b, ..] if *b < 0x20 => 1,
        _ => to(0, |b| b < 0x20),
    }
    .min(kept.len())
}

/// The parts of a CSI sequence: its parameters, with a prefix such as `?`, and
/// its last byte with what stands before it.
fn csi(token: &[u8]) -> Option<(&[u8], &[u8], u8)> {
    let body = token.strip_prefix(b"\x1b[")?;
    let (&last, body) = body.split_last()?;
    let cut = body.iter().position(|b| (0x20..=0x2f).contains(b)).unwrap_or(body.len());
    Some((&body[..cut], &body[cut..], last))
}

fn numbers(params: &[u8]) -> impl Iterator<Item = u32> {
    params
        .split(|&b| b == b';')
        .map(|n| std::str::from_utf8(n).ok().and_then(|n| n.parse().ok()).unwrap_or(0))
}

/// The private mode that a sequence sets or resets.
fn private_mode(token: &[u8]) -> Option<(u32, bool)> {
    if !token.starts_with(b"\x1b[?") {
        return None;
    }
    let (params, between, last) = csi(token)?;
    let mode = numbers(params.strip_prefix(b"?")?).next()?;
    (between.is_empty() && matches!(last, b'h' | b'l')).then_some((mode, last == b'h'))
}

/// A private mode that enters or leaves the full screen.
fn is_screen(mode: u32) -> bool {
    matches!(mode, 47 | 1047 | 1049)
}

/// The status that a stretch of output came to, to be said again.
#[derive(Default)]
struct Status {
    /// The records and what cleared one, oldest first: each with its id,
    /// whether it clears, and whether it was said on the full screen.
    records: Vec<(Vec<u8>, bool, bool, Vec<u8>)>,
    /// All records from before are gone.
    is_cleared: bool,
    /// The last progress, and whether it was said on the full screen.
    progress: Option<(Vec<u8>, bool)>,
    /// The output is on the full screen.
    is_full: bool,
    /// Bracketed paste was on and then switched off, and no prompt or end came
    /// after: a command runs.
    is_paste_off: bool,
    /// The mark that began a command (133;C), if no other mark came after.
    begun: Option<Vec<u8>>,
}

impl Status {
    fn take(&mut self, token: &[u8]) {
        if let Some((id, is_clear)) = said(token) {
            if id == b";" {
                self.progress = Some((token.to_vec(), self.is_full));
            } else if is_clear && id.is_empty() {
                (self.records, self.is_cleared) = (Vec::new(), true);
            } else {
                let is_under = |old: &[u8]| old.strip_prefix(id).is_some_and(|rest| rest.starts_with(b"/"));
                self.records.retain(|r| !(r.0 == id && (is_clear || !r.1) || is_clear && !r.1 && is_under(&r.0)));
                self.records.push((id.to_vec(), is_clear, self.is_full, token.to_vec()));
                if self.records.len() > RECORDS {
                    self.records.remove(0);
                }
            }
        }
    }

    /// A prompt, or a command's start or end: what was said before is over.
    fn over(&mut self) {
        (self.records, self.is_cleared) = (Vec::new(), true);
        self.progress = Some((b"\x1b]9;4;0\x1b\\".to_vec(), self.is_full));
    }

    /// The full screen is entered or left. Leaving it takes away what was said
    /// on it.
    fn screen(&mut self, is_full: bool) {
        self.is_full = is_full;
        if !is_full {
            self.records.retain(|r| !r.2);
            self.progress.take_if(|p| p.1);
        }
    }

    /// What says again that a command runs, where its start is gone. Only for
    /// the head of a replay, before what was said since.
    fn running(&self) -> impl Iterator<Item = &[u8]> {
        let paste: &[&[u8]] = if self.is_paste_off { &[b"\x1b[?2004h", b"\x1b[?2004l"] } else { &[] };
        paste.iter().copied().chain(self.begun.as_deref())
    }

    fn again(&self) -> impl Iterator<Item = &[u8]> {
        let cleared: Option<&[u8]> = self.is_cleared.then_some(b"\x1b]7501;state=clear\x1b\\");
        let records = self.records.iter().map(|r| &r.3[..]);
        cleared.into_iter().chain(records).chain(self.progress.iter().map(|p| &p.0[..]))
    }
}

/// What output that was cut off had set.
#[derive(Default)]
struct Set {
    modes: BTreeMap<u32, bool>,
    region: Vec<u8>,
    colours: Vec<u8>,
    lines: Vec<u8>,
    keypad: Vec<u8>,
    status: Status,
}

impl Set {
    fn take(&mut self, token: &[u8]) {
        match token {
            b"\x1bc" => *self = Set::default(),
            // A soft reset: cursor keys, origin, wrapping, the cursor shown,
            // reverse wrapping, the keypad, the region, styles and lines are as
            // at the start.
            b"\x1b[!p" => {
                let (modes, status) = (std::mem::take(&mut self.modes), std::mem::take(&mut self.status));
                *self = Set { modes, status, ..Set::default() };
                self.modes.retain(|mode, _| !matches!(mode, 1 | 6 | 7 | 25 | 45 | 66));
            }
            b"\x1b=" | b"\x1b>" => self.keypad = token.to_vec(),
            [0x1b, b'(', _] => self.lines = token.to_vec(),
            _ => {}
        }
        self.status.take(token);
        if let Some([mark, ..]) = token.strip_prefix(b"\x1b]133;") {
            if matches!(mark, b'A' | b'N' | b'C' | b'D') {
                self.status.over();
            }
            if matches!(mark, b'A' | b'N' | b'D') {
                self.status.is_paste_off = false;
            }
            self.status.begun = (*mark == b'C').then(|| token.to_vec());
        }
        if let Some((mode, on)) = private_mode(token) {
            if is_screen(mode) {
                self.status.screen(on);
            }
            // Bracketed paste switched off: a command begins.
            if mode == 2004 && !on && self.modes.get(&mode) != Some(&false) {
                self.status.over();
            }
            if mode == 2004 {
                self.status.is_paste_off = !on && (self.status.is_paste_off || self.modes.get(&mode) == Some(&true));
            }
            // A screen is not entered or left again where output was cut, and
            // 1048 saves or restores the cursor once: it is nothing that holds.
            if !is_screen(mode) && mode != 1048 {
                self.modes.insert(mode, on);
            }
        }
        let Some((params, between, last)) = csi(token) else { return };
        if !between.is_empty() {
            return;
        }
        match (params.first(), last) {
            (None | Some(b'0'..=b';'), b'r') => self.region = token.to_vec(),
            (None | Some(b'0'..=b';'), b'm') => {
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

    fn modes(&self) -> impl Iterator<Item = String> {
        self.modes.iter().map(|(mode, on)| format!("\x1b[?{mode}{}", if *on { 'h' } else { 'l' }))
    }

    fn again(&self, out: &mut Vec<u8>) {
        for mode in self.modes() {
            out.extend_from_slice(mode.as_bytes());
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
        for status in self.status.running().chain(self.status.again()) {
            out.extend_from_slice(status);
        }
    }
}

/// What the reader wrote, the oldest cut off beyond `most`.
struct Kept {
    bytes: VecDeque<u8>,
    most: usize,
    cut: Set,
    is_cut: bool,
    /// Bytes cut off so far: what a mark's place is counted from.
    gone: u64,
    /// The size at the first byte that is kept.
    first: Size,
    /// The changes of size after it, each with the place of the first byte
    /// that was written at it. No two have the same place.
    marks: VecDeque<(u64, Size)>,
    /// The status commands that the output ends with: what each speaks of,
    /// whether it clears, and its length.
    run: Vec<(Vec<u8>, bool, usize)>,
    /// This is the full screen's output.
    is_full_screen: bool,
}

impl Kept {
    fn new(most: usize, first: Size) -> Kept {
        let bytes = VecDeque::new();
        Kept { bytes, most, cut: Set::default(), is_cut: false, gone: 0, first, marks: VecDeque::new(), run: Vec::new(), is_full_screen: false }
    }

    /// The size at the last byte, and at what comes next.
    fn size(&self) -> Size {
        self.marks.back().map_or(self.first, |mark| mark.1)
    }

    /// From here on the output is for this size.
    fn resize(&mut self, size: Size) {
        self.run.clear();
        let at = self.gone + self.bytes.len() as u64;
        // Nothing was written at the size before: it never was.
        if self.marks.back().is_some_and(|mark| mark.0 == at) {
            self.marks.pop_back();
        }
        if self.bytes.is_empty() {
            self.first = size;
        } else if self.size() != size {
            self.marks.push_back((at, size));
            // The oldest goes, and what was written before it is read at its
            // size: a shell draws its line anew at each size, so a size that
            // is missing among the newest breaks the lines on the screen.
            if self.marks.len() > MARKS
                && let Some((_, size)) = self.marks.pop_front()
            {
                self.first = size;
            }
        }
    }

    fn push(&mut self, token: &[u8]) {
        // A status that only status commands followed is replaced by a newer
        // one: progress told without end takes no history.
        if let Some((id, is_clear)) = said(token) {
            if let Some(i) = self.run.iter().position(|old| old.0 == id && (is_clear || !old.1)) {
                let from = self.bytes.len() - self.run[i..].iter().map(|old| old.2).sum::<usize>();
                self.bytes.drain(from..from + self.run.remove(i).2);
            }
            if self.run.len() == RUN {
                self.run.remove(0);
            }
            self.run.push((id.to_vec(), is_clear, token.len()));
        } else {
            self.run.clear();
        }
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
        // A full screen that was left is cut whole, so that what was said on it
        // is not said again on the normal one.
        // (On the full screen another entry is no such thing: no leave follows.)
        while at < goal || !self.is_full_screen && self.cut.status.is_full && at < bytes.len() {
            let mut length = length(&bytes[at..]);
            // Text may be cut between any two letters, and text with no
            // control in it is one long run.
            if bytes[at] >= 0x20 && at < goal && at + length > goal {
                let mut end = goal;
                while end < at + length && bytes[end] & 0xc0 == 0x80 {
                    end += 1;
                }
                length = end - at;
            }
            self.cut.take(&bytes[at..at + length]);
            at += length;
        }
        self.run.clear();
        self.bytes.drain(..at);
        self.is_cut = true;
        self.gone += at as u64;
        while let Some(&(place, size)) = self.marks.front()
            && place <= self.gone
        {
            self.first = size;
            self.marks.pop_front();
        }
    }

    fn replay(&self, out: &mut Vec<u8>, sizes: &mut Vec<(usize, Size)>) {
        let mut size = |at: usize, size: Size| {
            if sizes.last().is_none_or(|last| last.1 != size) {
                sizes.push((at, size));
            }
        };
        size(out.len(), self.first);
        self.cut.again(out);
        let start = out.len();
        for &(place, mark) in &self.marks {
            size(start + (place - self.gone) as usize, mark);
        }
        let (a, b) = self.bytes.as_slices();
        out.extend_from_slice(a);
        out.extend_from_slice(b);
    }
}

/// The full screen, while it is shown.
struct Full {
    /// The sequence that entered it.
    entered: Vec<u8>,
    kept: Kept,
    /// The modes set on it, which hold when it is left.
    set: Set,
}

pub struct Screen {
    reader: Reader,
    history: Kept,
    full: usize,
    other: Option<Full>,
    /// The size in force.
    size: Size,
}

impl Screen {
    pub fn new(history: usize, full: usize, size: Size) -> Screen {
        Screen { reader: Reader::default(), history: Kept::new(history, size), full, other: None, size }
    }

    /// From here on the output is for this size. While the full screen is
    /// shown that is marked there: the normal screen is resized with it, and a
    /// window that reads both does the same.
    pub fn resize(&mut self, size: Size) {
        self.size = size;
        match &mut self.other {
            Some(other) => other.kept.resize(size),
            None => self.history.resize(size),
        }
    }

    pub fn push(&mut self, output: &[u8]) {
        let mut reader = std::mem::take(&mut self.reader);
        reader.read(output, &mut |token| self.keep(token));
        self.reader = reader;
    }

    fn keep(&mut self, token: &[u8]) {
        match private_mode(token) {
            Some((mode, true)) if is_screen(mode) && self.other.is_none() => {
                let kept = Kept { is_full_screen: true, ..Kept::new(self.full, self.size) };
                self.other = Some(Full { entered: token.to_vec(), kept, set: Set::default() });
                return;
            }
            Some((mode, false)) if is_screen(mode) => {
                // The entry and the leave stay in the history, with no drawing
                // between them: a terminal saves its cursor at the one, and a
                // program may leave once more to go back there.
                if let Some(other) = self.other.take() {
                    for mode in other.set.modes() {
                        self.history.push(mode.as_bytes());
                    }
                    self.history.push(&other.entered);
                    // What was said on it, before it takes that away.
                    for status in other.set.status.again() {
                        self.history.push(status);
                    }
                    // What the sizes came to while it was shown.
                    self.history.resize(self.size);
                }
                self.history.push(token);
                return;
            }
            _ => {}
        }
        if token == b"\x1bc" && self.other.take().is_some() {
            self.history.resize(self.size);
        }
        match &mut self.other {
            Some(other) => {
                other.set.take(token);
                other.kept.push(token);
            }
            None => self.history.push(token),
        }
    }

    /// What a window's terminal is given: at most a little more than the two
    /// limits together. Of what is not all there, only the start of a letter is
    /// given: the rest of a sequence reads as text.
    pub fn replay(&self) -> Vec<u8> {
        self.sized_replay().0
    }

    /// The replay, and the sizes it was written at: each with where in it the
    /// size begins, the first at 0, the last the size in force.
    pub fn sized_replay(&self) -> (Vec<u8>, Vec<(usize, Size)>) {
        let (mut out, mut sizes) = (Vec::new(), Vec::new());
        self.history.replay(&mut out, &mut sizes);
        if let Some(other) = &self.other {
            out.extend_from_slice(&other.entered);
            other.kept.replay(&mut out, &mut sizes);
        }
        // C2 may still be the start of a C1 control.
        if self.reader.state == State::Ground && self.reader.letter.first() != Some(&0xc2) {
            out.extend_from_slice(&self.reader.letter);
        }
        (out, sizes)
    }

    /// The full screen's oldest drawing is gone: its program is to draw anew.
    pub fn needs_redraw(&self) -> bool {
        self.other.as_ref().is_some_and(|other| other.kept.is_cut)
    }
}

#[cfg(test)]
mod tests;
