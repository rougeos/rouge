//! The sound server's monitor output (`pw-dump --monitor`), split into its objects without
//! trusting it.
//!
//! The monitor writes a JSON array of objects, then another at each change. It is another
//! program's output, so it is read as untrusted text: an object longer than the limit is skipped
//! whole, one that does not parse is skipped, each is counted, and nothing here panics. Brackets
//! inside strings are not counted, and a stray closing bracket does not take the depth below 0.

/// What the splitter finds.
#[derive(Debug, PartialEq)]
pub enum Piece {
    /// One object of an array: its bytes, a whole JSON object if the writer wrote one.
    Object(Vec<u8>),
    /// An array has ended: everything since the last end is one change.
    End,
}

pub struct Splitter {
    max: usize,
    depth: usize,
    in_string: bool,
    escaped: bool,
    /// The object being read: from its `{`, while `capture_at` is set.
    buf: Vec<u8>,
    capture_at: Option<usize>,
    is_over: bool,
    /// Objects longer than the limit, skipped.
    pub oversized: u64,
}

/// Deeper than this, the input is not what the monitor writes: what is read is dropped until the
/// depth comes back.
const MAX_DEPTH: usize = 128;

impl Splitter {
    pub fn new(max: usize) -> Self {
        Splitter { max, depth: 0, in_string: false, escaped: false, buf: Vec::new(), capture_at: None, is_over: false, oversized: 0 }
    }

    /// Reads `bytes`, and hands each piece it completes to `out`.
    pub fn feed(&mut self, bytes: &[u8], out: &mut impl FnMut(Piece)) {
        for &b in bytes {
            if self.capture_at.is_some() {
                if self.buf.len() < self.max {
                    self.buf.push(b);
                } else if !self.is_over {
                    self.is_over = true;
                    self.buf = Vec::new();
                }
            }
            if self.in_string {
                if self.escaped {
                    self.escaped = false;
                } else if b == b'\\' {
                    self.escaped = true;
                } else if b == b'"' {
                    self.in_string = false;
                }
                continue;
            }
            match b {
                b'"' if self.depth > 0 => self.in_string = true,
                b'{' | b'[' => {
                    if b == b'{' && self.capture_at.is_none() && self.depth <= 1 {
                        self.capture_at = Some(self.depth);
                        self.buf.clear();
                        self.buf.push(b);
                        self.is_over = false;
                    }
                    self.depth += 1;
                    if self.depth > MAX_DEPTH {
                        self.reset();
                    }
                }
                b'}' | b']' => {
                    self.depth = self.depth.saturating_sub(1);
                    if self.capture_at == Some(self.depth) {
                        self.capture_at = None;
                        if self.is_over {
                            self.oversized += 1;
                        } else {
                            out(Piece::Object(std::mem::take(&mut self.buf)));
                        }
                        self.is_over = false;
                    }
                    if self.depth == 0 && self.capture_at.is_none() && b == b']' {
                        out(Piece::End);
                    }
                }
                _ => {}
            }
        }
    }

    fn reset(&mut self) {
        self.depth = 0;
        self.in_string = false;
        self.escaped = false;
        self.buf = Vec::new();
        self.capture_at = None;
        self.is_over = false;
        self.oversized += 1;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn split(max: usize, chunks: &[&[u8]]) -> (Vec<Piece>, u64) {
        let mut s = Splitter::new(max);
        let mut out = Vec::new();
        for c in chunks {
            s.feed(c, &mut |p| out.push(p));
        }
        (out, s.oversized)
    }

    fn obj(s: &str) -> Piece {
        Piece::Object(s.as_bytes().to_vec())
    }

    #[test]
    fn two_arrays_of_objects() {
        let (out, n) = split(1024, &[b"[\n  {\"id\": 1, \"a\": [1, {\"b\": 2}]},\n  {\"id\": 2}\n]\n[ {\"id\": 3} ]\n"]);
        assert_eq!(out, vec![obj("{\"id\": 1, \"a\": [1, {\"b\": 2}]}"), obj("{\"id\": 2}"), Piece::End, obj("{\"id\": 3}"), Piece::End]);
        assert_eq!(n, 0);
    }

    #[test]
    fn brackets_inside_strings_and_escapes() {
        let (out, _) = split(1024, &[br#"[{"s": "a } ] [ { \" still \\"}]"#]);
        assert_eq!(out, vec![obj(r#"{"s": "a } ] [ { \" still \\"}"#), Piece::End]);
    }

    #[test]
    fn an_object_cut_across_reads() {
        let (out, _) = split(1024, &[b"[{\"id\"", b": 7, \"s\": \"x", b"}\"}", b"]"]);
        assert_eq!(out, vec![obj("{\"id\": 7, \"s\": \"x}\"}"), Piece::End]);
    }

    #[test]
    fn a_cut_off_object_is_never_handed_on() {
        // The writer ended in the middle of an object: nothing is handed on for it.
        let (out, _) = split(1024, &[b"[{\"id\": 1}, {\"id\": 2, \"info\": {\"props\": "]);
        assert_eq!(out, vec![obj("{\"id\": 1}")]);
    }

    #[test]
    fn an_oversized_object_is_skipped_and_counted() {
        let big = format!("[{{\"id\": 1, \"s\": \"{}\"}}, {{\"id\": 2}}]", "x".repeat(5000));
        let (out, n) = split(100, &[big.as_bytes()]);
        assert_eq!(out, vec![obj("{\"id\": 2}"), Piece::End]);
        assert_eq!(n, 1);
    }

    #[test]
    fn stray_closers_and_deep_nesting_do_not_panic() {
        let (out, _) = split(64, &[b"]]]}}} [{\"id\": 1}]"]);
        assert!(out.contains(&obj("{\"id\": 1}")));
        let deep = "[".repeat(10_000) + &"]".repeat(10_000) + "[{\"id\": 9}]";
        let (out, n) = split(64, &[deep.as_bytes()]);
        assert!(n >= 1);
        assert_eq!(out.last(), Some(&Piece::End));
    }
}
