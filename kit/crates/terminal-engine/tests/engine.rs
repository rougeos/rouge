//! The engine behind the control: what it draws of a program's output, what it sends for keys,
//! pastes and the mouse, and what it selects. Run with the feature `linked` and the library built
//! (tests/ci/terminal-engine.sh).
#![cfg(feature = "linked")]

use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use kit_core::terminal::engine::*;
use kit_core::terminal::screen::Screen;
use kit_core::terminal::{Call, News, Terminal, Took};

fn size(columns: u16, rows: u16) -> Size {
    Size { columns, rows }
}

fn engine(columns: u16, rows: u16) -> Box<dyn Engine> {
    kit_terminal_engine::engine(size(columns, rows))
}

fn feed(e: &mut Box<dyn Engine>, text: &str) -> Effects {
    e.feed(text.as_bytes(), Source::Live)
}

fn rows(e: &mut Box<dyn Engine>) -> Vec<Row> {
    let mut all = vec![Row::default(); usize::from(e.size().rows)];
    let mut row = Row::default();
    e.damage_all();
    e.read_changes(&mut row, &mut |at, r| all[usize::from(at)] = r.clone());
    all
}

fn screen(e: &mut Box<dyn Engine>) -> Vec<String> {
    rows(e).iter().map(Row::line).collect()
}

fn changed(e: &mut Box<dyn Engine>) -> Vec<u16> {
    let mut at = Vec::new();
    e.read_changes(&mut Row::default(), &mut |row, _| at.push(row));
    at
}

fn press(key: KeyName, ctrl: bool, alt: bool, shift: bool) -> KeyPress {
    KeyPress { key, mods: KeyMods { ctrl, alt, shift, meta: false }, is_repeat: false }
}

fn key(e: &mut Box<dyn Engine>, k: KeyName) -> Vec<u8> {
    e.key(press(k, false, false, false))
}

#[test]
fn output_is_drawn_with_its_colors_and_wide_letters() {
    let mut e = engine(20, 3);
    feed(&mut e, "\x1b[1;31mred\x1b[0m \x1b[38;2;1;2;3;48;5;57mx\x1b[0m\r\n世界 e\u{301} 👨‍👩‍👧|\r\n\x1b[4:3mu\x1b[0m");
    let all = rows(&mut e);
    let cells: Vec<(String, Cell)> = all[0].cells().map(|(t, c)| (t.to_owned(), *c)).collect();
    assert_eq!(cells[0].0, "r");
    assert!(cells[0].1.style.is_bold);
    assert_eq!(cells[0].1.style.fg, Ink::Indexed(1));
    assert_eq!(cells[4].1.style.fg, Ink::Rgb(1, 2, 3));
    assert_eq!(cells[4].1.style.bg, Ink::Indexed(57));
    let wide: Vec<(String, u8)> = all[1].cells().map(|(t, c)| (t.to_owned(), c.width)).collect();
    assert_eq!(&wide[..2], &[("世".to_owned(), 2), (String::new(), 0)]);
    assert_eq!(wide[5].0, "e\u{301}");
    assert!(wide.iter().any(|(t, w)| t == "👨‍👩‍👧" && *w == 2), "{wide:?}");
    assert_eq!(all[2].cells().next().unwrap().1.style.underline, Underline::Curly);
}

#[test]
fn only_changed_rows_are_read_and_a_row_tells_that_it_wraps() {
    let mut e = engine(10, 4);
    feed(&mut e, "one\r\ntwo");
    assert_eq!(changed(&mut e), [0, 1, 2, 3]);
    assert_eq!(changed(&mut e), Vec::<u16>::new());
    feed(&mut e, "!");
    assert_eq!(changed(&mut e), [1]);
    feed(&mut e, "\r\nabcdefghijklmn");
    let all = rows(&mut e);
    assert!(all[2].is_wrapped && !all[3].is_wrapped);
    assert_eq!(all[3].line(), "klmn");
}

#[test]
fn questions_are_answered_live_and_never_from_history() {
    let mut e = engine(20, 3);
    assert_eq!(feed(&mut e, "ab\x1b[6n").replies, b"\x1b[1;3R");
    let replayed = e.feed(b"\x1b[6n\x1b[c\x07\x1b]52;c;aGk=\x07\x1b]0;a title\x07", Source::Replay);
    assert_eq!(replayed, Effects { title: Some("a title".into()), ..Effects::default() });
    // And nothing of them waits for the next live bytes.
    assert_eq!(feed(&mut e, "x"), Effects::default());
}

const ST: &str = "\x1b\\";
/// "hello", as a program sends it.
const HELLO: &str = "aGVsbG8=";

/// What `bytes` did, fed in the pieces that `at` cuts them into: the copies, and the answers.
fn fed(e: &mut Box<dyn Engine>, pieces: &[&[u8]]) -> (Vec<String>, Vec<u8>) {
    let (mut copies, mut replies) = (Vec::new(), Vec::new());
    for piece in pieces {
        let effects = e.feed(piece, Source::Live);
        copies.extend(effects.copy);
        replies.extend(effects.replies);
    }
    (copies, replies)
}

#[test]
fn a_program_copies_to_the_clipboard() {
    for end in ["\x07", ST] {
        // The clipboard by its letter, or by none, as tmux says it.
        for to in ["c", ""] {
            let copy = format!("a\x1b]52;{to};{HELLO}{end}b");
            for at in 0..=copy.len() {
                let mut e = engine(20, 3);
                let (copies, replies) = fed(&mut e, &[&copy.as_bytes()[..at], &copy.as_bytes()[at..]]);
                assert_eq!((copies, replies), (vec!["hello".to_string()], Vec::new()), "{copy:?} cut at {at}");
                assert_eq!(rows(&mut e)[0].line(), "ab");
            }
            let one_at_a_time: Vec<&[u8]> = copy.as_bytes().chunks(1).collect();
            assert_eq!(fed(&mut engine(20, 3), &one_at_a_time).0, ["hello"], "{copy:?} byte by byte");
        }
    }
    // Text with more than one line, and of other letters; the padding may be left off.
    let mut e = engine(20, 3);
    assert_eq!(feed(&mut e, "\x1b]52;c;w6kKdHdv\x07").copy.as_deref(), Some("é\ntwo"));
    assert_eq!(feed(&mut e, "\x1b]52;c;aGVsbG8\x07").copy.as_deref(), Some("hello"));
}

#[test]
fn what_is_no_whole_copy_to_the_clipboard_is_dropped_whole() {
    let hostile = [
        // Other selections, and more than one.
        format!("\x1b]52;p;{HELLO}\x07"),
        format!("\x1b]52;s;{HELLO}\x07"),
        format!("\x1b]52;q;{HELLO}\x07"),
        format!("\x1b]52;0;{HELLO}\x07"),
        format!("\x1b]52;cp;{HELLO}\x07"),
        format!("\x1b]52;pc;{HELLO}{ST}"),
        format!("\x1b]52;C;{HELLO}\x07"),
        format!("\x1b]052;c;{HELLO}\x07"),
        // Not base64, and not text.
        "\x1b]52;c;aGVs!bG8=\x07".to_string(),
        "\x1b]52;c;aGVsbG8=aGVsbG8=\x07".to_string(),
        "\x1b]52;c;aGVsb\x07".to_string(),
        "\x1b]52;c;/w==\x07".to_string(),
        "\x1b]52;c;aMM=\x07".to_string(),
        // Nothing: a program does not empty the clipboard.
        "\x1b]52;c;\x07".to_string(),
        // Cut off: cancelled, run into another sequence, or never ended.
        format!("\x1b]52;c;{HELLO}\x18"),
        format!("\x1b]52;c;{HELLO}\x1a"),
        format!("\x1b]52;c;{HELLO}\x1b[m"),
        format!("\x1b]52;c;{HELLO}\x1b]0;t\x07"),
        format!("\x1b]52;c;{HELLO}"),
        // Another protocol's copy.
        format!("\x1b]1337;Copy=:{HELLO}\x07"),
        format!("\x1b]5522;type=write{ST}\x1b]5522;type=wdata:mime=dGV4dC9wbGFpbg==;{HELLO}{ST}\x1b]5522;type=wdata{ST}"),
    ];
    for bytes in &hostile {
        for at in 0..=bytes.len() {
            let mut e = engine(20, 3);
            let (copies, _) = fed(&mut e, &[&bytes.as_bytes()[..at], &bytes.as_bytes()[at..]]);
            assert!(copies.is_empty(), "{bytes:?} cut at {at}: {copies:?}");
            // And the next copy is whole.
            let next = feed(&mut e, &format!("\x18\x1b]52;c;{HELLO}\x07"));
            assert_eq!(next.copy.as_deref(), Some("hello"), "after {bytes:?}");
        }
    }
    // Clearing the history leaves an open sequence as it is.
    let mut e = engine(20, 3);
    assert_eq!(feed(&mut e, &format!("\x1b]52;c;{HELLO}")).copy, None);
    e.clear_history();
    assert_eq!(feed(&mut e, "\x07").copy.as_deref(), Some("hello"));
}

#[test]
fn a_copy_has_a_limit() {
    let copy = |bytes: usize| format!("\x1b]52;c;{}\x07", "YWFh".repeat(bytes.div_ceil(3)));
    let mut e = engine(20, 3);
    // A mebibyte of text is the most: 349525 threes and one more byte.
    let most = format!("\x1b]52;c;{}YQ==\x07", "YWFh".repeat((1 << 20) / 3));
    assert_eq!(feed(&mut e, &most).copy.map(|c| c.len()), Some(1 << 20));
    assert_eq!(feed(&mut e, &copy((1 << 20) + 1)).copy, None);
    // Past what the library holds of an open sequence, in pieces.
    let endless = "YWFh".repeat(1 << 20);
    assert_eq!(feed(&mut e, "\x1b]52;c;").copy, None);
    for _ in 0..3 {
        assert_eq!(feed(&mut e, &endless), Effects::default());
    }
    assert_eq!(feed(&mut e, "\x07"), Effects::default());
    assert_eq!(feed(&mut e, &copy(3)).copy.as_deref(), Some("aaa"));
}

#[test]
fn a_read_is_answered_at_once_and_empty() {
    for end in ["\x07", ST] {
        for (asked, answered) in [("c", "c"), ("", "c"), ("p", "p"), ("s", "s"), ("q", "c")] {
            let question = format!("\x1b]52;{asked};?{end}");
            for at in 0..=question.len() {
                let mut e = engine(20, 3);
                // Something was copied just before: nothing of it comes back.
                feed(&mut e, &format!("\x1b]52;c;{HELLO}\x07"));
                let (copies, replies) = fed(&mut e, &[&question.as_bytes()[..at], &question.as_bytes()[at..]]);
                assert!(copies.is_empty());
                assert_eq!(String::from_utf8(replies).unwrap(), format!("\x1b]52;{answered};{end}"), "{question:?} cut at {at}");
            }
        }
    }
    // A flood of them: whole answers, and no more than are held of one feed.
    let mut e = engine(20, 3);
    let replies = feed(&mut e, &"\x1b]52;c;?\x07".repeat(100_000)).replies;
    assert!(replies.len() <= 64 * 1024 && !replies.is_empty(), "{}", replies.len());
    assert!(replies.chunks(8).all(|r| r == b"\x1b]52;c;\x07"));
}

#[test]
fn a_program_is_told_that_it_can_copy() {
    let mut e = engine(20, 3);
    assert_eq!(feed(&mut e, "\x1b[c").replies, b"\x1b[?62;22;52c");
    // XTGETTCAP of "Ms": the string for a copy, as terminfo writes it, which is how the library answers.
    let hex = |s: &str| s.bytes().map(|b| format!("{b:02X}")).collect::<String>();
    let answer = format!("\x1bP1+r{}={}{ST}", hex("Ms"), hex(r"\E]52;%p1%s;%p2%s\007"));
    assert_eq!(String::from_utf8(feed(&mut e, &format!("\x1bP+q{}{ST}", hex("Ms"))).replies).unwrap(), answer);
}

#[test]
fn history_copies_nothing_and_is_asked_nothing() {
    let all = format!("\x1b]52;c;{HELLO}\x07\x1b]52;;{HELLO}{ST}\x1b]52;c;?\x07\x1b[c\x1bP+q4D73{ST}");
    let mut e = engine(20, 3);
    assert_eq!(e.feed(all.as_bytes(), Source::Replay), Effects::default());
    assert_eq!(feed(&mut e, "x"), Effects::default());
    // A copy that history began is none, wherever it ends.
    let copy = format!("\x1b]52;c;{HELLO}{ST}");
    for at in 3..copy.len() {
        let mut e = engine(20, 3);
        assert_eq!(e.feed(&copy.as_bytes()[..at], Source::Replay), Effects::default());
        assert_eq!(e.feed(&copy.as_bytes()[at..], Source::Live).copy, None, "live from {at}");
        assert_eq!(feed(&mut e, &copy).copy.as_deref(), Some("hello"));
    }
}

#[test]
fn keys_are_encoded_as_the_program_asks() {
    let mut e = engine(20, 3);
    let ctrl = |e: &mut Box<dyn Engine>, c: char| e.key(press(KeyName::Char(c), true, false, false));
    assert_eq!(key(&mut e, KeyName::Char('a')), b"a");
    assert_eq!(key(&mut e, KeyName::Char('%')), b"%");
    assert_eq!(key(&mut e, KeyName::Char('é')), "é".as_bytes());
    assert_eq!(key(&mut e, KeyName::Char(' ')), b" ");
    for (c, byte) in [('c', 3u8), ('d', 4), ('z', 26), ('a', 1), ('[', 27)] {
        assert_eq!(ctrl(&mut e, c), [byte], "Control-{c}");
    }
    // On a Mac, Option types letters of its own and is no Alt.
    if !cfg!(target_os = "macos") {
        assert_eq!(e.key(press(KeyName::Char('b'), false, true, false)), b"\x1bb");
    }
    assert_eq!(key(&mut e, KeyName::Enter), b"\r");
    assert_eq!(key(&mut e, KeyName::Tab), b"\t");
    assert_eq!(e.key(press(KeyName::Tab, false, false, true)), b"\x1b[Z");
    assert_eq!(key(&mut e, KeyName::Backspace), b"\x7f");
    assert_eq!(key(&mut e, KeyName::Escape), b"\x1b");
    assert_eq!(key(&mut e, KeyName::Up), b"\x1b[A");
    assert_eq!(key(&mut e, KeyName::Delete), b"\x1b[3~");
    assert_eq!(key(&mut e, KeyName::PageDown), b"\x1b[6~");
    assert_eq!(key(&mut e, KeyName::Function(1)), b"\x1bOP");
    assert_eq!(key(&mut e, KeyName::Function(5)), b"\x1b[15~");
    assert_eq!(e.key(press(KeyName::Right, true, false, false)), b"\x1b[1;5C");
    feed(&mut e, "\x1b[?1h");
    assert_eq!(key(&mut e, KeyName::Up), b"\x1bOA");
    assert!(e.modes().is_application_cursor);
}

#[test]
fn a_paste_cannot_end_its_own_mark() {
    let mut e = engine(20, 3);
    assert_eq!(e.paste("a\nb"), b"a\rb");
    feed(&mut e, "\x1b[?2004h");
    let pasted = e.paste("a\x1b[201~rm\n");
    assert!(pasted.starts_with(b"\x1b[200~") && pasted.ends_with(b"\x1b[201~"), "{pasted:?}");
    let inside = &pasted[6..pasted.len() - 6];
    assert!(!inside.contains(&0x1b), "{inside:?}");
}

#[test]
fn the_mouse_and_the_focus_are_told_only_to_a_program_that_asked() {
    let mut e = engine(20, 5);
    let at = |action, button| MouseEvent { action, button, column: 4, row: 2, mods: KeyMods::default() };
    assert_eq!(e.mouse(at(Pointer::Press, Some(Button::Left))), b"");
    assert_eq!(e.focus(true), b"");
    feed(&mut e, "\x1b[?1000h\x1b[?1006h\x1b[?1004h");
    assert_eq!(e.mouse(at(Pointer::Press, Some(Button::Left))), b"\x1b[<0;5;3M");
    assert_eq!(e.mouse(at(Pointer::Release, Some(Button::Left))), b"\x1b[<0;5;3m");
    assert_eq!(e.mouse(at(Pointer::Press, Some(Button::WheelUp))), b"\x1b[<64;5;3M");
    assert_eq!(e.mouse(at(Pointer::Motion, None)), b"");
    assert_eq!(e.focus(true), b"\x1b[I");
    assert_eq!(e.focus(false), b"\x1b[O");
}

#[test]
fn a_selection_joins_wrapped_lines_and_stays_on_its_text() {
    let mut e = engine(10, 4);
    feed(&mut e, "alpha beta gamma\r\ndelta");
    e.select(Select::Start { column: 6, row: 0, unit: Unit::Cell });
    assert!(!e.has_selection());
    e.select(Select::Extend { column: 2, row: 1 });
    assert_eq!(e.selected_text().as_deref(), Some("beta ga"));
    let all = rows(&mut e);
    assert_eq!((all[0].selected, all[1].selected, all[2].selected), (Some((6, 9)), Some((0, 2)), None));
    // Output scrolls it: it stays on the same letters.
    feed(&mut e, "\r\n1\r\n2\r\n3");
    assert_eq!(e.selected_text().as_deref(), Some("beta ga"));
    e.select(Select::Clear);
    assert_eq!(e.selected_text(), None);
    e.select(Select::All);
    assert_eq!(e.selected_text().as_deref(), Some("alpha beta gamma\ndelta\n1\n2\n3"));
}

#[test]
fn words_and_lines_are_selected_whole_and_extend_by_them() {
    let mut e = engine(20, 3);
    feed(&mut e, "one two three");
    e.select(Select::Start { column: 5, row: 0, unit: Unit::Word });
    assert_eq!(e.selected_text().as_deref(), Some("two"));
    e.select(Select::Extend { column: 9, row: 0 });
    assert_eq!(e.selected_text().as_deref(), Some("two three"));
    e.select(Select::Extend { column: 0, row: 0 });
    assert_eq!(e.selected_text().as_deref(), Some("one two"));
    e.select(Select::Start { column: 2, row: 0, unit: Unit::Line });
    assert_eq!(e.selected_text().as_deref(), Some("one two three"));
}

#[test]
fn history_is_kept_scrolled_and_bounded() {
    let mut e = engine(20, 5);
    for n in 0..100 {
        feed(&mut e, &format!("line {n}\r\n"));
    }
    assert_eq!(e.history_length(), 96);
    assert_eq!(e.line(0), ("line 0".to_owned(), false));
    e.scroll(96);
    assert_eq!((e.scrolled(), screen(&mut e)[0].as_str(), e.cursor().is_visible), (96, "line 0", false));
    e.scroll(-1000);
    assert_eq!(e.scrolled(), 0);
    e.set_history_limit(1000);
    for n in 0..50_000 {
        feed(&mut e, &format!("more {n}\r\n"));
    }
    // The library lets whole pages go, so it keeps somewhat more than asked.
    assert!(e.history_length() < 3000, "{}", e.history_length());
    e.clear_history();
    assert_eq!(e.history_length(), 0);
    assert_eq!(screen(&mut e)[3], "more 49999");
}

#[test]
fn a_reset_leaves_nothing_of_the_program_before() {
    let mut e = engine(20, 3);
    feed(&mut e, "old\r\n\x1b[?2004h\x1b[?1000h\x1b[31m\x1b]0;x");
    e.reset();
    assert_eq!(screen(&mut e), ["", "", ""]);
    assert_eq!(e.modes(), Modes { is_alternate_scroll: e.modes().is_alternate_scroll, ..Modes::default() });
    assert_eq!(feed(&mut e, "new").title, None);
    assert_eq!(screen(&mut e)[0], "new");
}

#[test]
fn a_link_is_found_where_the_program_put_it() {
    let mut e = engine(20, 3);
    feed(&mut e, "\x1b]8;;https://example.org/a\x07here\x1b]8;;\x07 not");
    assert_eq!(e.link_at(2, 0).as_deref(), Some("https://example.org/a"));
    assert_eq!(e.link_at(6, 0), None);
    assert_eq!(e.link_at(200, 9), None);
}

#[test]
fn a_resize_rewraps_and_takes_hostile_sizes() {
    let mut e = engine(10, 4);
    feed(&mut e, "abcdefghijklmn");
    e.resize(size(20, 4));
    assert_eq!(screen(&mut e)[0], "abcdefghijklmn");
    e.resize(size(0, 0));
    assert_eq!(e.size(), Size::LEAST);
    e.resize(size(u16::MAX, u16::MAX));
    assert_eq!(e.size(), size(1000, 1000));
    feed(&mut e, "still here");
}

fn until(mut is_so: impl FnMut() -> bool) {
    let began = Instant::now();
    while !is_so() {
        assert!(began.elapsed() < Duration::from_secs(20), "waited too long");
        std::thread::sleep(Duration::from_millis(1));
    }
}

#[test]
fn through_the_control_a_key_reaches_the_program_and_nothing_does_in_a_replay() {
    let heard = Arc::new(Mutex::new(Vec::new()));
    let kept = heard.clone();
    let t = Terminal::new(engine(20, 3), Arc::new(move |_, n| kept.lock().unwrap().push(n)));
    let enter = press(KeyName::Enter, false, false, false);
    t.key(enter);
    t.paste("x");
    t.write(b"\x1b[6nhistory".to_vec());
    t.go_live();
    until(|| t.screen_text() == "history");
    assert_eq!(*heard.lock().unwrap(), []);
    t.key(enter);
    let sent = |ticket| News::Call { ticket, call: Call::Input(b"\r".to_vec()) };
    until(|| !heard.lock().unwrap().is_empty());
    let News::Call { ticket, .. } = heard.lock().unwrap()[0].clone() else { panic!() };
    assert_eq!(heard.lock().unwrap()[0], sent(ticket));
    let mut screen = Screen::default();
    assert_eq!(screen.draw(&t, 0, |r, _| r.line()).rows[0], "history");
}

#[test]
fn the_older_lines_go_in_the_middle_of_a_sequence_and_it_stays_whole() {
    let mut e = engine(20, 3);
    for n in 0..20 {
        feed(&mut e, &format!("line {n}\r\n"));
    }
    // A color half said, and a letter of two bytes.
    feed(&mut e, "a\x1b[3");
    e.clear_history();
    feed(&mut e, "1mb");
    e.feed(b"\xc3", Source::Live);
    e.clear_history();
    e.feed(b"\xa9c", Source::Live);
    assert_eq!(e.history_length(), 0);
    let all = rows(&mut e);
    assert_eq!(all[2].line(), "abéc");
    assert_eq!(all[2].cells().nth(1).unwrap().1.style.fg, Ink::Indexed(1));
    // A title half said stays unsaid until it ends.
    assert_eq!(feed(&mut e, "\x1b]0;half a").title, None);
    e.clear_history();
    assert_eq!(feed(&mut e, " title\x07").title.as_deref(), Some("half a title"));
}

#[test]
fn a_scroll_as_far_as_a_number_goes_is_a_scroll_that_way() {
    let mut e = engine(20, 3);
    for n in 0..20 {
        feed(&mut e, &format!("line {n}\r\n"));
    }
    e.scroll(isize::MAX);
    assert_eq!(e.scrolled(), e.history_length());
    e.scroll(isize::MIN);
    assert_eq!(e.scrolled(), 0);
}

/// The control's part with this engine: a question that no view is there for is answered all the
/// same, and a read of the clipboard is answered empty.
#[test]
fn a_read_of_the_clipboard_is_answered_empty_with_a_view_and_without() {
    let (send, heard) = std::sync::mpsc::channel();
    let send = Mutex::new(send);
    let t = Terminal::new(engine(20, 5), Arc::new(move |_, n| _ = send.lock().unwrap().send(n)));
    t.go_live();
    for has_view in [true, false] {
        t.set_view(has_view);
        t.write(b"\x1b]52;c;?\x07".to_vec());
        let News::Call { ticket, call } = heard.recv_timeout(Duration::from_secs(20)).expect("an answer") else { panic!("no call") };
        assert_eq!(call, Call::Input(b"\x1b]52;c;\x07".to_vec()), "with a view: {has_view}");
        t.answered(ticket, Took::Written);
    }
}

/// A real bracketed paste that has begun when its view goes is finished, its end mark with it,
/// before the answer to a question that was asked meanwhile.
#[test]
fn a_bracketed_paste_that_has_begun_gets_its_end_without_a_view() {
    let (send, heard) = std::sync::mpsc::channel();
    let send = Mutex::new(send);
    let t = Terminal::new(engine(20, 5), Arc::new(move |_, n| _ = send.lock().unwrap().send(n)));
    let next = || loop {
        if let News::Call { ticket, call: Call::Input(bytes) } = heard.recv_timeout(Duration::from_secs(20)).expect("news") {
            return (ticket, bytes);
        }
    };
    let title = || while !matches!(heard.recv_timeout(Duration::from_secs(20)).expect("news"), News::Title(_)) {};
    t.go_live();
    t.write(b"\x1b[?2004h\x1b]0;ready\x07".to_vec());
    title();
    t.paste(&"x".repeat(100_000));
    let (ticket, first) = next();
    t.set_view(false);
    t.write(b"\x1b]52;c;?\x07\x1b]0;asked\x07".to_vec());
    title();
    t.answered(ticket, Took::Written);
    let (ticket, rest) = next();
    assert_eq!([first, rest].concat(), format!("\x1b[200~{}\x1b[201~", "x".repeat(100_000)).into_bytes());
    t.answered(ticket, Took::Written);
    assert_eq!(next().1, b"\x1b]52;c;\x07".to_vec());
}

type Heard = std::sync::mpsc::Receiver<kit_core::terminal::News>;

/// A live control over a new engine.
fn control() -> (Terminal, Heard) {
    let (send, heard) = std::sync::mpsc::channel();
    let send = Mutex::new(send);
    let t = Terminal::new(engine(20, 5), Arc::new(move |_, n| _ = send.lock().unwrap().send(n)));
    t.go_live();
    (t, heard)
}

/// Writes output and waits until it is parsed: a title said after it has come.
fn say(t: &Terminal, heard: &Heard, output: &str) {
    t.write(format!("{output}\x1b]0;said\x07").into_bytes());
    while !matches!(heard.recv_timeout(Duration::from_secs(20)).expect("the title"), News::Title(_)) {}
}

/// The question about a paste, which is the next thing heard: nothing was sent before it.
fn asked(heard: &Heard) -> (u64, usize) {
    match heard.recv_timeout(Duration::from_secs(20)).expect("a question") {
        News::ConfirmPaste { ticket, lines } => (ticket, lines),
        other => panic!("not a question: {other:?}"),
    }
}

/// The next thing heard, which is input, taken as written.
fn sent(t: &Terminal, heard: &Heard) -> Vec<u8> {
    match heard.recv_timeout(Duration::from_secs(20)).expect("input") {
        News::Call { ticket, call: Call::Input(bytes) } => {
            t.answered(ticket, Took::Written);
            bytes
        }
        other => panic!("not input: {other:?}"),
    }
}

fn silent(heard: &Heard) {
    std::thread::sleep(Duration::from_millis(200));
    assert_eq!(heard.try_iter().collect::<Vec<_>>(), []);
}

#[test]
fn several_lines_for_a_program_that_marks_nothing_wait_for_a_yes_and_go_once() {
    let (t, heard) = control();
    t.paste("one\ntwo\nthree");
    let (ticket, lines) = asked(&heard);
    assert_eq!(lines, 3);
    silent(&heard);
    t.answer_paste(ticket + 1, true);
    silent(&heard);
    t.answer_paste(ticket, true);
    assert_eq!(sent(&t, &heard), b"one\rtwo\rthree");
    t.answer_paste(ticket, true);
    silent(&heard);
}

#[test]
fn after_a_no_nothing_of_it_is_sent_and_the_next_paste_is_asked_about_again() {
    let (t, heard) = control();
    t.paste("one\ntwo");
    let (ticket, _) = asked(&heard);
    t.answer_paste(ticket, false);
    t.answer_paste(ticket, true);
    silent(&heard);
    t.paste("x\ry");
    let (ticket, lines) = asked(&heard);
    assert_eq!(lines, 2);
    t.answer_paste(ticket, true);
    assert_eq!(sent(&t, &heard), b"x\ry");
}

#[test]
fn a_line_break_at_the_very_end_is_one_and_the_two_signs_together_are_one() {
    for (pasted, lines, goes) in [
        ("ls\n", 1, "ls\r"),
        ("ls\r", 1, "ls\r"),
        ("ls\r\n", 1, "ls\r"),
        ("\n", 1, "\r"),
        ("a\r\nb\r\n", 2, "a\rb\r"),
        ("a\n\n", 2, "a\r\r"),
    ] {
        let (t, heard) = control();
        t.paste(pasted);
        let (ticket, counted) = asked(&heard);
        assert_eq!(counted, lines, "{pasted:?}");
        t.answer_paste(ticket, true);
        assert_eq!(sent(&t, &heard), goes.as_bytes(), "{pasted:?}");
    }
}

#[test]
fn one_line_and_a_marked_paste_go_with_no_question() {
    let (t, heard) = control();
    t.paste("echo\tone line");
    assert_eq!(sent(&t, &heard), b"echo\tone line");
    say(&t, &heard, "\x1b[?2004h");
    t.paste("one\r\ntwo\n");
    assert_eq!(sent(&t, &heard), b"\x1b[200~one\r\ntwo\n\x1b[201~");
    silent(&heard);
}

#[test]
fn another_paste_while_one_waits_is_let_go() {
    let (t, heard) = control();
    t.paste("one\ntwo");
    let (ticket, _) = asked(&heard);
    t.paste("three\nfour");
    t.paste("five");
    silent(&heard);
    t.answer_paste(ticket, true);
    assert_eq!(sent(&t, &heard), b"one\rtwo");
    silent(&heard);
}

#[test]
fn a_paste_that_waits_goes_as_the_program_asks_when_the_yes_comes() {
    let (t, heard) = control();
    t.paste("one\ntwo");
    let (ticket, _) = asked(&heard);
    say(&t, &heard, "\x1b[?2004h");
    silent(&heard);
    t.answer_paste(ticket, true);
    assert_eq!(sent(&t, &heard), b"\x1b[200~one\ntwo\x1b[201~");
}

#[test]
fn a_reset_the_views_going_and_a_way_that_is_over_drop_a_paste_that_waits() {
    for way in ["reset", "no view", "over"] {
        let (t, heard) = control();
        t.paste("one\ntwo");
        // With the way over: found out by a call that was out when the question came.
        if way == "over" {
            let (ticket, _) = asked(&heard);
            say(&t, &heard, "\x1b[6n");
            let News::Call { ticket: call, .. } = heard.recv_timeout(Duration::from_secs(20)).expect("an answer") else { panic!("no call") };
            t.answered(call, Took::Over);
            assert_eq!(heard.recv_timeout(Duration::from_secs(20)).expect("news"), News::PasteDropped(ticket));
            t.answer_paste(ticket, true);
        } else {
            let (ticket, _) = asked(&heard);
            if way == "reset" {
                t.reset();
                t.go_live();
            } else {
                t.set_view(false);
                t.set_view(true);
            }
            t.answer_paste(ticket, true);
        }
        silent(&heard);
        // Nothing is held any more: the next one is asked about.
        if way != "over" {
            t.paste("x\ny");
            assert_eq!(asked(&heard).1, 2, "{way}");
        }
    }
}

#[test]
fn a_paste_has_no_key_in_it_and_cannot_end_its_mark_the_other_way() {
    let mut e = engine(20, 3);
    // Not marked: tab and the line breaks are all that is left of the controls.
    assert_eq!(e.paste("a\x07b\x0bc\x0cd\x01e\tf\u{9b}g\u{85}h"), b"a b c d e\tf g h");
    feed(&mut e, "\x1b[?2004h");
    let pasted = e.paste("a\u{9b}201~b\x0cc");
    assert_eq!(pasted, b"\x1b[200~a 201~b\x0cc\x1b[201~");
}

/// The rows of a terminal and which of them go on in the next one.
fn lines(t: &Terminal) -> Vec<(String, bool)> {
    Screen::default().draw(t, 0, |r, _| (r.line(), r.is_wrapped)).rows
}

/// What a shell printed at 110 columns and then, redrawing its prompt eight times, at 87 (T2916):
/// written again with each size at its place, a view of 87 by 22 shows the rows and line breaks of
/// the terminal that was there all along. At one width it does not.
#[test]
fn a_replay_with_its_sizes_in_order_shows_what_was_shown_live() {
    let redraw = |spaces| format!("\r{}\r", " ".repeat(spaces));
    let second = format!("{}#prompt$ size\r\n22 87\r\n", redraw(86).repeat(8));
    let view = size(87, 22);
    for spaces in [86, 109] {
        let first = format!("{}@prompt$ size\r\n30 110\r\n", redraw(spaces));
        let shown = |is_replay: bool, sizes: [Size; 2]| {
            let (send, heard) = std::sync::mpsc::channel();
            let send = Mutex::new(send);
            let t = Terminal::new(engine(80, 24), Arc::new(move |_, n| _ = send.lock().unwrap().send(n)));
            t.window_holds(view);
            if !is_replay {
                t.go_live();
            }
            for (at, text) in sizes.into_iter().zip([&first, &second]) {
                t.set_size(at);
                t.write(text.as_bytes().to_vec());
            }
            t.go_live();
            // Heard after all that was written before it.
            t.write(b"\x1b]0;done\x07".to_vec());
            while heard.recv_timeout(Duration::from_secs(10)).expect("the title") != News::Title("done".into()) {}
            assert_eq!(t.size(), view);
            lines(&t)
        };
        let live = shown(false, [size(110, 30), view]);
        assert_eq!(shown(true, [size(110, 30), view]), live, "{spaces} spaces");
        assert_ne!(shown(true, [size(80, 24), view]), live, "{spaces} spaces: the check tells nothing");
    }
}

/// Not a check: how long a replay with the most sizes a session keeps (256, T2917) takes, over a
/// full history, and how long the window's thread waits for a drawing meanwhile. Run alone and
/// optimized: `cargo test --release ... -- --ignored --nocapture figures_for_a_replay`.
#[test]
#[ignore]
fn figures_for_a_replay_with_many_sizes() {
    const LINES: usize = 10_000;
    const SIZES: usize = 256;
    let line = |n: usize| format!("{n:05} {}\r\n", "word ".repeat(19));
    let at = |n: usize| size([110, 87, 80, 100][n % 4], 30);
    // `spread`: the sizes all through the history, as a window that was dragged now and then.
    // Else all of them after it, each followed by one line: the most that each can cost.
    for (what, spread, changes) in [("one size", true, 1), ("spread", true, SIZES), ("after the history", false, SIZES), ("one size", true, 1)] {
        for is_drawn in [true, false] {
            let (send, heard) = std::sync::mpsc::channel();
            let send = Mutex::new(send);
            let t = Terminal::new(engine(80, 24), Arc::new(move |_, n| _ = send.lock().unwrap().send(n)));
            t.window_holds(size(100, 30));
            t.reset();
            let began = Instant::now();
            if spread {
                for n in 0..changes {
                    t.set_size(at(n));
                    t.write((n * LINES / changes..(n + 1) * LINES / changes).map(line).collect::<String>().into_bytes());
                }
            } else {
                t.set_size(at(0));
                t.write((0..LINES).map(line).collect::<String>().into_bytes());
                for n in 1..changes {
                    t.set_size(at(n));
                    t.write(line(n).into_bytes());
                }
            }
            t.go_live();
            t.write(b"\x1b]0;done\x07".to_vec());
            let queued = began.elapsed();
            let (mut screen, mut waits) = (Screen::default(), Vec::new());
            loop {
                match heard.recv_timeout(Duration::from_millis(if is_drawn { 16 } else { 1 })) {
                    Ok(News::Title(_)) => break,
                    Ok(_) => continue,
                    Err(_) => assert!(began.elapsed() < Duration::from_secs(300), "no end"),
                }
                if is_drawn {
                    let from = Instant::now();
                    screen.draw(&t, 0, |r, _| r.line());
                    waits.push(from.elapsed());
                }
            }
            let all = began.elapsed();
            waits.sort();
            let of = |share: usize| waits.get(waits.len().saturating_sub(1) * share / 100).copied().unwrap_or_default();
            println!("FIGURE replay, {what}, {changes} sizes, {}: {all:?} until parsed (queued in {queued:?}); {} drawings, a drawing median {:?}, 95th {:?}, most {:?}", if is_drawn { "drawn" } else { "not drawn" }, waits.len(), of(50), of(95), of(100));
        }
    }
}
