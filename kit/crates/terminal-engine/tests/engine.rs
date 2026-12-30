//! The engine behind the control: what it draws of a program's output, what it sends for keys,
//! pastes and the mouse, and what it selects. Run with the feature `linked` and the library built
//! (tests/ci/terminal-engine.sh).
#![cfg(feature = "linked")]

use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use kit_core::terminal::engine::*;
use kit_core::terminal::screen::Screen;
use kit_core::terminal::{Call, News, Terminal};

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

#[test]
fn a_program_sets_the_clipboard_and_never_reads_it() {
    let mut e = engine(20, 3);
    let effects = feed(&mut e, "\x1b]52;c;aGVsbG8=\x07\x07\x1b]2;two\x07");
    assert_eq!(effects.copy.as_deref(), Some("hello"));
    assert!(effects.has_bell);
    assert_eq!(effects.title.as_deref(), Some("two"));
    let asked = feed(&mut e, "\x1b]52;c;?\x07");
    assert_eq!(asked.copy, None);
    let answer = String::from_utf8(asked.replies).unwrap();
    assert!(!answer.contains("aGVsbG8"), "{answer:?}");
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
