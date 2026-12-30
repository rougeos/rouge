//! A fixed set of sequences, each with what xterm and today's terminals do.
use crate::engine::*;

type R = Result<(), String>;

struct T<E: Engine>(E);

impl<E: Engine> T<E> {
    fn new(c: usize, r: usize) -> Self {
        T(E::new(c, r, 1000))
    }
    fn f(&mut self, s: &str) -> &mut Self {
        self.0.feed(s.as_bytes());
        self
    }
    fn cell(&mut self, row: isize, col: usize) -> Cell {
        self.0.cell(row, col)
    }
    fn row(&mut self, row: isize, cols: usize) -> String {
        let mut s = String::new();
        for c in 0..cols {
            let cell = self.cell(row, c);
            if cell.wide == 2 {
                continue;
            }
            if cell.text.is_empty() { s.push(' ') } else { s.push_str(&cell.text) }
        }
        s.trim_end().to_owned()
    }
    fn rows(&mut self, n: isize, cols: usize) -> Vec<String> {
        (0..n).map(|r| self.row(r, cols)).collect()
    }
    fn cur(&mut self) -> (usize, usize) {
        self.0.cursor()
    }
    fn reply(&mut self) -> String {
        String::from_utf8_lossy(&self.0.take_replies()).escape_debug().to_string()
    }
}

fn eq<A: PartialEq + std::fmt::Debug>(got: A, want: A) -> R {
    if got == want { Ok(()) } else { Err(format!("got {got:?}, want {want:?}")) }
}

fn screen<E: Engine>(input: &str, want: &[&str]) -> R {
    let mut t = T::<E>::new(10, 5);
    t.f(input);
    let got = t.rows(5, 10);
    let mut w: Vec<String> = want.iter().map(|s| s.to_string()).collect();
    w.resize(5, String::new());
    eq(got, w)
}

fn reply<E: Engine>(input: &str, ok: impl Fn(&str) -> bool) -> R {
    let mut t = T::<E>::new(80, 24);
    t.f(input);
    let got = t.reply();
    if ok(&got) { Ok(()) } else { Err(format!("replied \"{got}\"")) }
}

fn flag<E: Engine>(sgr: &str, f: u16) -> R {
    let mut t = T::<E>::new(10, 2);
    t.f(sgr).f("x");
    eq(t.cell(0, 0).flags & f, f)
}

fn fg<E: Engine>(sgr: &str, want: Color) -> R {
    let mut t = T::<E>::new(10, 2);
    t.f(sgr).f("x");
    eq(t.cell(0, 0).fg, want)
}

/// The cell text, its width, and where the cursor ends.
fn glyph<E: Engine>(setup: &str, s: &str, width: usize) -> R {
    let mut t = T::<E>::new(10, 2);
    t.f(setup).f(s);
    let c = t.cell(0, 0);
    eq((c.text, t.cur().1), (s.to_owned(), width))
}

fn all_text<E: Engine>(t: &mut T<E>, cols: usize, rows: usize) -> String {
    let h = t.0.history() as isize;
    (-h..rows as isize).map(|r| t.row(r, cols)).collect::<String>()
}

pub fn cases<E: Engine>() -> Vec<(&'static str, Box<dyn Fn() -> R>)> {
    let mut v: Vec<(&'static str, Box<dyn Fn() -> R>)> = Vec::new();
    macro_rules! case {
        ($name:expr, $body:expr) => {
            v.push(($name, Box::new(move || $body)))
        };
    }
    // Cursor, erasing, scrolling.
    case!("cursor position CUP", screen::<E>("\x1b[2;3Hx", &["", "  x"]));
    case!("cursor moves CUU CUD CUF CUB", screen::<E>("\x1b[3;3H\x1b[Aa\x1b[Bb\x1b[3Cc\x1b[6Dd", &["", "  a", "  db   c"]));
    case!("erase to end of line", screen::<E>("abcdef\x1b[1;3H\x1b[K", &["ab"]));
    case!("erase to start of screen", screen::<E>("aaa\r\nbbb\r\nccc\x1b[2;2H\x1b[1J", &["", "  b", "ccc"]));
    case!("insert and delete characters", screen::<E>("abcdef\x1b[1;2H\x1b[2@\x1b[1;1H\x1b[P", &["  bcdef"]));
    case!("insert and delete lines", screen::<E>("a\r\nb\r\nc\x1b[2;1H\x1b[L\x1b[4;1H\x1b[M", &["a", "", "b"]));
    case!("scroll region", screen::<E>("1\r\n2\r\n3\r\n4\r\n5\x1b[2;4r\x1b[4;1H\n", &["1", "3", "4", "", "5"]));
    case!("reverse index at the top", screen::<E>("a\r\nb\x1b[1;1H\x1bM", &["", "a", "b"]));
    case!("origin mode", screen::<E>("\x1b[2;4r\x1b[?6h\x1b[1;1Hx", &["", "x"]));
    case!("autowrap waits at the last column", {
        let mut t = T::<E>::new(10, 5);
        t.f("0123456789");
        eq(t.cur().0, 0)?;
        t.f("a");
        eq(t.rows(2, 10), vec!["0123456789".into(), "a".into()])
    });
    case!("autowrap off", screen::<E>("\x1b[?7l0123456789ab", &["012345678b"]));
    case!("tab stops", screen::<E>("a\tb\r\n\x1b[1;5H\x1bH\x1b[2;1H\tc", &["a       b", "    c"]));
    case!("line drawing set", screen::<E>("\x1b(0lqk\x1b(B", &["\u{250c}\u{2500}\u{2510}"]));
    case!("repeat last character REP", screen::<E>("a\x1b[3b", &["aaaa"]));
    case!("erase characters ECH", screen::<E>("abcdef\x1b[1;2H\x1b[3X", &["a   ef"]));
    case!("selective scroll up SU", screen::<E>("a\r\nb\r\nc\x1b[S", &["b", "c"]));
    case!("alternate screen keeps the first", screen::<E>("main\x1b[?1049h\x1b[2J\x1b[Halt\x1b[?1049l", &["main"]));
    case!("left and right margins", screen::<E>("abcde\r\nfghij\x1b[?69h\x1b[2;4s\x1b[1;2H\x1b[M", &["aghie", "f   j"]));
    case!("fill rectangle DECFRA", screen::<E>("\x1b[65;1;1;2;3$x", &["AAA", "AAA"]));
    case!("soft reset DECSTR", screen::<E>("\x1b[2;4r\x1b[?6h\x1b[!p\x1b[1;1Hx", &["x"]));
    case!("full reset RIS", screen::<E>("abc\x1b[31m\x1bc", &[""]));
    case!("clear scrollback 3J", {
        let mut t = T::<E>::new(10, 3);
        t.f("1\r\n2\r\n3\r\n4\r\n5\x1b[3J");
        eq(t.0.history(), 0)
    });
    case!("alignment test DECALN", screen::<E>("\x1b#8", &["EEEEEEEEEE", "EEEEEEEEEE", "EEEEEEEEEE", "EEEEEEEEEE", "EEEEEEEEEE"]));

    // Colors and styles.
    case!("bold italic strike inverse", flag::<E>("\x1b[1;3;7;9m", BOLD | ITALIC | INVERSE | STRIKE));
    case!("curly underline 4:3", flag::<E>("\x1b[4:3m", UNDERLINE));
    case!("underline off 4:0", {
        let mut t = T::<E>::new(10, 2);
        t.f("\x1b[4m\x1b[4:0mx");
        eq(t.cell(0, 0).flags, 0)
    });
    case!("16 colors", fg::<E>("\x1b[31m", Color::Indexed(1)));
    case!("bright colors", fg::<E>("\x1b[92m", Color::Indexed(10)));
    case!("256 colors", fg::<E>("\x1b[38;5;123m", Color::Indexed(123)));
    case!("true color with semicolons", fg::<E>("\x1b[38;2;1;2;3m", Color::Rgb(1, 2, 3)));
    case!("true color with colons", fg::<E>("\x1b[38:2::1:2:3m", Color::Rgb(1, 2, 3)));
    case!("erase keeps the background color", {
        let mut t = T::<E>::new(10, 3);
        t.f("\x1b[48;2;9;8;7m\x1b[2J");
        eq(t.cell(1, 4).bg, Color::Rgb(9, 8, 7))
    });

    // Wide letters, accents, emoji.
    case!("wide CJK letter", glyph::<E>("", "\u{6f22}", 2));
    case!("combining accent", glyph::<E>("", "e\u{301}", 1));
    case!("several combining marks", glyph::<E>("", "a\u{301}\u{323}\u{302}", 1));
    case!("emoji", glyph::<E>("", "\u{1f600}", 2));
    case!("emoji with a skin tone (mode 2027)", glyph::<E>("\x1b[?2027h", "\u{1f44d}\u{1f3fd}", 2));
    case!("joined emoji family (mode 2027)", glyph::<E>("\x1b[?2027h", "\u{1f468}\u{200d}\u{1f469}\u{200d}\u{1f467}", 2));
    case!("flag (mode 2027)", glyph::<E>("\x1b[?2027h", "\u{1f1eb}\u{1f1f7}", 2));
    case!("emoji presentation selector (mode 2027)", glyph::<E>("\x1b[?2027h", "\u{2764}\u{fe0f}", 2));
    case!("wide letter does not fit the last column", {
        let mut t = T::<E>::new(5, 3);
        t.f("abcd\u{6f22}");
        eq(t.rows(2, 5), vec!["abcd".into(), "\u{6f22}".into()])
    });
    case!("overwriting half a wide letter clears it", screen::<E>("\u{6f22}\u{5b57}\x1b[1;2Hx", &[" x\u{5b57}"]));
    case!("invalid UTF-8 is replaced", {
        let mut t = T::<E>::new(10, 2);
        t.0.feed(b"a\xff\xfeb\xc3");
        t.f("c");
        let r = t.row(0, 10);
        if r.starts_with('a') && r.contains('b') && r.ends_with('c') && r.contains('\u{fffd}') { Ok(()) } else { Err(format!("row {r:?}")) }
    });
    case!("a sequence split between reads", screen::<E>("", &[""]).and({
        let mut t = T::<E>::new(10, 2);
        for b in "\x1b[38;2;1;2;3m\u{6f22}".as_bytes() {
            t.0.feed(&[*b]);
        }
        let c = t.cell(0, 0);
        eq((c.text, c.fg), ("\u{6f22}".to_owned(), Color::Rgb(1, 2, 3)))
    }));

    // Links, clipboard, queries.
    case!("hyperlink OSC 8", {
        let mut t = T::<E>::new(20, 2);
        t.f("\x1b]8;;https://example.org/a\x1b\\link\x1b]8;;\x1b\\ no");
        eq((t.cell(0, 0).link, t.cell(0, 5).link), (Some("https://example.org/a".to_owned()), None))
    });
    case!("program sets the clipboard OSC 52", {
        let mut t = T::<E>::new(10, 2);
        t.f("\x1b]52;c;aGVsbG8=\x07");
        eq(t.0.take_clipboard(), vec!["hello".to_owned()])
    });
    case!("clipboard read is answered, with nothing", reply::<E>("\x1b]52;c;?\x07", |r| r.contains("]52;c;") && (r.ends_with("52;c;\\u{7}") || r.ends_with("52;c;\\u{1b}\\\\"))));
    case!("device attributes DA1", reply::<E>("\x1b[c", |r| r.contains("[?") && r.ends_with('c')));
    case!("secondary attributes DA2", reply::<E>("\x1b[>c", |r| r.contains("[>") && r.ends_with('c')));
    case!("cursor position report", reply::<E>("\x1b[3;7H\x1b[6n", |r| r.ends_with("[3;7R")));
    case!("status report", reply::<E>("\x1b[5n", |r| r.ends_with("[0n")));
    case!("mode query DECRQM", reply::<E>("\x1b[?2004h\x1b[?2004$p", |r| r.ends_with("[?2004;1$y")));
    case!("synchronized output is known (2026)", reply::<E>("\x1b[?2026$p", |r| r.ends_with("$y") && !r.ends_with(";0$y")));
    case!("version query XTVERSION", reply::<E>("\x1b[>q", |r| r.contains("P>|")));
    case!("background color query OSC 11", reply::<E>("\x1b]11;?\x07", |r| r.contains("]11;rgb:")));
    case!("setting query DECRQSS", reply::<E>("\x1b[1m\x1bP$qm\x1b\\", |r| r.contains("P1$r")));
    case!("terminfo query XTGETTCAP", reply::<E>("\x1bP+q544e\x1b\\", |r| r.contains("+r")));
    case!("kitty keyboard query", reply::<E>("\x1b[>5u\x1b[?u", |r| r.ends_with("[?5u")));
    case!("title is not echoed back to the program", reply::<E>("\x1b]0;rm -rf\x07\x1b[21t", |r| !r.contains("rm -rf")));
    case!("unknown sequence does not answer or print", {
        let mut t = T::<E>::new(20, 2);
        t.f("\x1bP1;2|zz\x1b\\\x1b_Gzz\x1b\\\x1b]9999;x\x07ok");
        eq((t.row(0, 20), t.reply()), ("ok".to_owned(), String::new()))
    });

    // Modes.
    case!("bracketed paste", {
        let mut t = T::<E>::new(10, 2);
        t.f("\x1b[?2004h");
        let on = t.0.modes().bracketed_paste;
        t.f("\x1b[?2004l");
        eq((on, t.0.modes().bracketed_paste), (true, false))
    });
    case!("mouse modes 1000 1002 1003", {
        let mut ok = Vec::new();
        for m in [1000, 1002, 1003] {
            let mut t = T::<E>::new(10, 2);
            t.f(&format!("\x1b[?{m}h"));
            let on = t.0.modes().mouse;
            t.f(&format!("\x1b[?{m}l"));
            ok.push(on && !t.0.modes().mouse);
        }
        eq(ok, vec![true; 3])
    });
    case!("SGR mouse mode 1006 known", reply::<E>("\x1b[?1006h\x1b[?1006$p", |r| r.ends_with("[?1006;1$y")));
    case!("kitty keyboard push and pop", {
        let mut t = T::<E>::new(10, 2);
        t.f("\x1b[>5u");
        let a = t.0.modes().kitty_flags;
        t.f("\x1b[<u");
        eq((a, t.0.modes().kitty_flags), (Some(5), Some(0)))
    });

    // Resize.
    case!("narrower reflows a long line", {
        let mut t = T::<E>::new(20, 4);
        t.f("abcdefghijklmnop\r\nz");
        t.0.resize(8, 4);
        eq(all_text(&mut t, 8, 4), "abcdefghijklmnopz".to_owned())?;
        t.0.resize(20, 4);
        eq((t.row(0, 20), t.row(1, 20)), ("abcdefghijklmnop".to_owned(), "z".to_owned()))
    });
    case!("history reflows too", {
        let mut t = T::<E>::new(20, 3);
        for i in 0..30 {
            t.f(&format!("line-{i:02}-abcdefgh\r\n"));
        }
        t.0.resize(10, 3);
        let n = all_text(&mut t, 10, 3);
        t.0.resize(20, 3);
        let w = all_text(&mut t, 20, 3);
        let want: String = (0..30).map(|i| format!("line-{i:02}-abcdefgh")).collect();
        eq((n == want, w == want), (true, true))
    });
    case!("wide letters survive reflow", {
        let mut t = T::<E>::new(10, 4);
        t.f("a\u{6f22}\u{5b57}\u{6f22}\u{5b57}b");
        t.0.resize(4, 6);
        eq(all_text(&mut t, 4, 6), "a\u{6f22}\u{5b57}\u{6f22}\u{5b57}b".to_owned())
    });
    case!("links survive reflow", {
        let mut t = T::<E>::new(20, 3);
        t.f("0123456789\x1b]8;;u:x\x1b\\AB\x1b]8;;\x1b\\");
        t.0.resize(8, 3);
        let h = t.0.history() as isize;
        let found = (-h..3).flat_map(|r| (0..8).map(move |c| (r, c))).map(|(r, c)| t.cell(r, c)).find(|c| c.text == "A");
        eq(found.and_then(|c| c.link), Some("u:x".to_owned()))
    });
    case!("alternate screen does not reflow into history", {
        let mut t = T::<E>::new(10, 3);
        t.f("\x1b[?1049h0123456789");
        t.0.resize(5, 3);
        eq(t.0.history(), 0)
    });
    // Damage.
    case!("one typed letter changes one row", {
        let mut t = T::<E>::new(40, 10);
        t.f("a\r\nb\r\nc");
        t.0.changed();
        t.f("x");
        eq(t.0.changed(), vec![2])
    });
    case!("writing one far row changes few rows", {
        let mut t = T::<E>::new(40, 10);
        t.f("a");
        t.0.changed();
        t.f("\x1b[8;1Hz");
        let c = t.0.changed();
        if c.contains(&7) && c.len() <= 2 { Ok(()) } else { Err(format!("rows {c:?}")) }
    });
    case!("nothing fed, at most the cursor row", {
        let mut t = T::<E>::new(40, 10);
        t.f("a");
        t.0.changed();
        let c = t.0.changed();
        if c.len() <= 1 { Ok(()) } else { Err(format!("rows {c:?}")) }
    });

    // Hostile input.
    for (name, seq) in [
        ("a huge repeat REP ends quickly", "a\x1b[999999999b"),
        ("a huge scroll SU ends quickly", "a\x1b[999999999S"),
        ("a huge line insert IL ends quickly", "a\x1b[999999999L"),
        ("a huge character insert ICH ends quickly", "a\x1b[999999999@"),
    ] {
        case!(name, {
            let start = std::time::Instant::now();
            let mut t = T::<E>::new(80, 24);
            t.f(seq);
            let s = start.elapsed();
            if s.as_millis() < 500 { Ok(()) } else { Err(format!("took {s:?}")) }
        });
    }
    case!("replay leaves nothing behind", {
        let mut t = T::<E>::new(80, 24);
        t.f("\x1b[c\x1b[6n\x1b]52;c;aGVsbG8=\x07\x1b]52;c;?\x07");
        t.0.take_replies();
        t.0.take_clipboard();
        t.f("after");
        eq((t.reply(), t.0.take_clipboard().len()), (String::new(), 0))
    });
    case!("a long run of combining marks is bounded", {
        let mut t = T::<E>::new(10, 2);
        t.f("a");
        t.f(&"\u{301}".repeat(100_000));
        let n = t.cell(0, 0).text.chars().count();
        if n <= 128 { Ok(()) } else { Err(format!("{n} code points in one cell")) }
    });
    case!("scrollback limit holds", {
        let mut t = T::<E>::new(40, 5);
        for i in 0..20_000 {
            t.f(&format!("{i}\r\n"));
        }
        let h = t.0.history();
        if (900..=2000).contains(&h) { Ok(()) } else { Err(format!("{h} rows kept for a limit of 1000")) }
    });
    v
}

pub fn run<E: Engine>() {
    std::panic::set_hook(Box::new(|_| {}));
    let cases = cases::<E>();
    let mut bad = 0;
    let trace = std::env::var_os("TRACE").is_some();
    for (name, f) in &cases {
        if trace {
            println!("RUN {name}");
        }
        let r = std::panic::catch_unwind(std::panic::AssertUnwindSafe(f)).unwrap_or_else(|p| {
            let m = p.downcast_ref::<String>().cloned().or_else(|| p.downcast_ref::<&str>().map(|s| s.to_string()));
            Err(format!("PANIC: {}", m.unwrap_or_default()))
        });
        if let Err(e) = r {
            bad += 1;
            println!("WRONG {} | {name} | {e}", E::NAME);
        }
    }
    println!("CHECK {} | {} of {} right", E::NAME, cases.len() - bad, cases.len());
}

/// Sizes an app must never pass, tried alone: one column, one row, with a wide letter.
pub fn tiny<E: Engine>() {
    for (c, r) in [(2, 1), (1, 1)] {
        println!("TINY {} | trying {c} by {r}", E::NAME);
        let mut t = T::<E>::new(10, 3);
        t.f("abc\u{6f22}");
        t.0.resize(c, r);
        t.f("\u{6f22}xyz\x1b[5;5H\t");
        t.0.resize(10, 3);
        println!("TINY {} | {c} by {r} survived", E::NAME);
    }
}
