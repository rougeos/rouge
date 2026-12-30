//! A program's output is hostile: broken and oversized sequences, in pieces cut anywhere, with
//! sizes, scrolls and selections in between. The library is built with its safety checks, so a
//! fault in it ends this test.
#![cfg(feature = "linked")]

use kit_core::terminal::engine::*;

/// The same bytes each run for a seed.
struct Random(u64);

impl Random {
    fn below(&mut self, n: usize) -> usize {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        (self.0 % n as u64) as usize
    }
}

const PARTS: &[&[u8]] = &[
    // A copy and its read, in halves.
    b"\x1b]52;c;", b"\x1b]52;;", b"aGVsbG8=", b";?",
    b"\x1b", b"[", b"]", b"P", b"_", b"^", b"X", b"\\", b"\x07", b";", b":", b"?", b"$", b"\"", b"'", b" ", b"!", b"#", b"(", b"*", b">", b"=",
    b"0", b"1", b"2", b"4", b"5", b"8", b"9", b"38", b"48", b"52", b"1049", b"2004", b"1000", b"1006", b"2026", b"65535", b"4294967295", b"18446744073709551616",
    b"m", b"H", b"J", b"K", b"L", b"M", b"P", b"X", b"@", b"r", b"s", b"u", b"h", b"l", b"n", b"c", b"t", b"b", b"d", b"q", b"p", b"x", b"z", b"{", b"}", b"~",
    b"\r", b"\n", b"\t", b"\x08", b"\x0e", b"\x0f", b"\x18", b"\x1a", b"\x7f", b"\x00", b"\x84", b"\x9b", b"\x9d",
    "a".as_bytes(), "世".as_bytes(), "\u{301}".as_bytes(), "\u{200d}".as_bytes(), "👨".as_bytes(), "\u{fe0f}".as_bytes(), "🇫".as_bytes(), "\u{e0061}".as_bytes(),
    b"\xff", b"\xc3", b"\xe4\xb8", b"\x1b[", b"\x1b]8;;", b"\x1b]52;c;", b"\x1b]0;", b"\x1bP+q", b"\x1b_G", b"\x1b[>1u", b"\x1b#8", b"\x1bc", b"\x1b[!p",
];

fn bytes(r: &mut Random) -> Vec<u8> {
    let mut out = Vec::new();
    for _ in 0..r.below(200) {
        match r.below(20) {
            0 => out.push(r.below(256) as u8),
            // One part many times over: endless parameters, marks on one cell, a title with no end.
            1 => {
                let part = PARTS[r.below(PARTS.len())];
                (0..r.below(300)).for_each(|_| out.extend_from_slice(part));
            }
            _ => out.extend_from_slice(PARTS[r.below(PARTS.len())]),
        }
    }
    out
}

fn act(r: &mut Random, e: &mut Box<dyn Engine>) {
    let (column, row) = (r.below(300) as u16, r.below(100) as u16);
    match r.below(12) {
        0 => e.resize(Size { columns: r.below(120) as u16, rows: r.below(40) as u16 }),
        1 => e.scroll(r.below(400) as isize - 200),
        2 => e.select(Select::Start { column, row, unit: [Unit::Cell, Unit::Word, Unit::Line][r.below(3)] }),
        3 => e.select(Select::Extend { column, row }),
        4 => {
            e.select(Select::All);
            _ = e.selected_text();
        }
        5 => _ = e.link_at(column, row),
        6 => _ = e.mouse(MouseEvent { action: [Pointer::Press, Pointer::Release, Pointer::Motion][r.below(3)], button: Some(Button::Left), column, row, mods: KeyMods::default() }),
        7 => _ = e.key(KeyPress { key: [KeyName::Up, KeyName::Enter, KeyName::Char('c'), KeyName::Function(200)][r.below(4)], mods: KeyMods { ctrl: r.below(2) == 0, alt: r.below(2) == 0, shift: false, meta: false }, is_repeat: false }),
        8 => _ = e.paste("a\x1b[201~\nb"),
        9 => _ = e.line(r.below(20_000)),
        10 => e.clear_history(),
        _ => {
            if r.below(10) == 0 {
                e.reset();
            }
        }
    }
}

fn read(e: &mut Box<dyn Engine>) {
    let columns = usize::from(e.size().columns);
    let rows = e.size().rows;
    e.read_changes(&mut Row::default(), &mut |at, row| {
        assert!(at < rows);
        assert_eq!(row.cells().count(), columns);
        assert!(row.cells().all(|(letter, _)| letter.len() <= 64));
    });
    let c = e.cursor();
    assert!(usize::from(c.column) < columns && c.row < rows);
}

#[test]
fn broken_sequences_break_nothing() {
    let seeds: u64 = std::env::var("KIT_VT_SEEDS").ok().and_then(|s| s.parse().ok()).unwrap_or(40);
    for seed in 1..=seeds {
        // Said as it goes, so that a run that hangs or dies names its seed (--nocapture).
        println!("seed {seed}");
        let mut r = Random(seed.wrapping_mul(0x9E37_79B9_7F4A_7C15) | 1);
        let mut e = kit_terminal_engine::engine(Size { columns: 2 + r.below(80) as u16, rows: 1 + r.below(30) as u16 });
        e.set_history_limit(r.below(5000));
        for _ in 0..10 {
            let data = bytes(&mut r);
            let mut at = 0;
            while at < data.len() {
                let end = data.len().min(at + 1 + r.below(600));
                let effects = e.feed(&data[at..end], Source::Live);
                assert!(effects.replies.len() <= 64 << 10);
                assert!(effects.copy.is_none_or(|c| c.len() <= 1 << 20));
                assert!(effects.title.is_none_or(|t| t.len() <= 4096));
                at = end;
                if r.below(8) == 0 {
                    act(&mut r, &mut e);
                    read(&mut e);
                }
            }
            read(&mut e);
        }
    }
}

#[test]
fn oversized_strings_are_bounded() {
    let mut e = kit_terminal_engine::engine(Size { columns: 80, rows: 24 });
    for start in [&b"\x1b]0;"[..], b"\x1b]52;c;", b"\x1bP", b"\x1b_G", b"\x1b[", b"\x1b]8;;"] {
        e.feed(start, Source::Live);
        for _ in 0..64 {
            let effects = e.feed(&vec![b'A'; 1 << 20], Source::Live);
            assert!(effects.copy.is_none_or(|c| c.len() <= 1 << 20));
        }
        let effects = e.feed(b"\x07\x1b\\", Source::Live);
        assert!(effects.copy.is_none_or(|c| c.len() <= 1 << 20));
        assert!(effects.title.is_none_or(|t| t.len() <= 4096));
        e.reset();
    }
    // Marks without end on one cell.
    e.feed(b"a", Source::Live);
    e.feed("\u{301}".repeat(1 << 20).as_bytes(), Source::Live);
    read(&mut e);
}
