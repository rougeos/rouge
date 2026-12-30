//! The terminal control's own part (kit_core::terminal), over the scripted stand-in.

use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::mpsc::{Receiver, channel};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use kit_core::terminal::control::{HELD, INPUT_HELD, PIECE, text_of};
use kit_core::terminal::engine::{Damage, Engine, Ink, Source, Underline};
use kit_core::terminal::stand_in::StandIn;
use kit_core::terminal::{Call, News, Size, Terminal, Took};

const WAIT: Duration = Duration::from_secs(20);

fn size(columns: u16, rows: u16) -> Size {
    Size { columns, rows }
}

fn terminal(columns: u16, rows: u16) -> (Terminal, Receiver<News>) {
    let (send, heard) = channel();
    let send = Mutex::new(send);
    let t = Terminal::new(
        Box::new(StandIn::new(size(columns, rows))),
        Arc::new(move |n| _ = send.lock().unwrap().send(n)),
    );
    (t, heard)
}

fn until(mut is_so: impl FnMut() -> bool) {
    let began = Instant::now();
    while !is_so() {
        assert!(began.elapsed() < WAIT, "waited too long");
        std::thread::sleep(Duration::from_millis(1));
    }
}

fn shows(t: &Terminal, text: &str) {
    until(|| t.screen_text() == text);
}

fn quiet(heard: &Receiver<News>) {
    std::thread::sleep(Duration::from_millis(50));
    assert_eq!(heard.try_iter().collect::<Vec<_>>(), []);
}

/// The next call to the program.
fn call(heard: &Receiver<News>) -> (u64, Call) {
    loop {
        if let News::Call { ticket, call } = heard.recv_timeout(WAIT).expect("a call") {
            return (ticket, call);
        }
    }
}

/// A script of colored lines, about `bytes` long, that ends with a screen reading `done`.
fn flood(bytes: usize) -> Vec<u8> {
    let mut script = Vec::with_capacity(bytes + 100);
    let mut n = 0;
    while script.len() < bytes {
        script.extend_from_slice(
            format!(
                "s fg={} bold\np line {n} of the flood, héllo 世界\nn\n",
                n % 16
            )
            .as_bytes(),
        );
        n += 1;
    }
    script.extend_from_slice(b"clear\np done\n");
    script
}

// 1. The engine's side and the stand-in.

#[test]
fn stand_in_prints_wide_letters_marks_and_styles() {
    let mut e = StandIn::new(size(8, 2));
    e.feed(
        "s bold fg=1 under=curly ul=#ff8000\np a世e\u{301}\n".as_bytes(),
        Source::Live,
    );
    let row = e.row(0);
    assert_eq!(
        row.cells.iter().map(|c| c.width).collect::<Vec<_>>(),
        [1, 2, 0, 1, 1, 1, 1, 1]
    );
    assert_eq!(row.cells[3].text, "e\u{301}");
    assert_eq!(text_of(&row), "a世e\u{301}");
    let s = row.cells[1].style;
    assert!(
        s.is_bold
            && s.fg == Ink::Indexed(1)
            && s.underline == Underline::Curly
            && s.underline_ink == Ink::Rgb(255, 128, 0)
    );
}

#[test]
fn stand_in_wraps_scrolls_into_history_and_keeps_half_lines() {
    let mut e = StandIn::new(size(4, 2));
    e.feed(b"p abc", Source::Live);
    assert_eq!(text_of(&e.row(0)), "");
    e.feed(b"def\nn\np g\n", Source::Live);
    assert_eq!(e.history_length(), 1);
    assert_eq!(
        (text_of(&e.row(0)), e.row(0).is_wrapped),
        ("abcd".into(), true)
    );
    assert_eq!(
        (text_of(&e.row(1)), text_of(&e.row(2))),
        ("ef".into(), "g".into())
    );
}

#[test]
fn stand_in_says_what_changed() {
    let mut e = StandIn::new(size(8, 3));
    assert_eq!(e.take_damage(), Damage::All);
    e.feed(b"m 0 1\np x\n", Source::Live);
    assert_eq!(e.take_damage(), Damage::Rows(vec![0, 1]));
    assert_eq!(e.take_damage(), Damage::Rows(vec![]));
}

// 3. Output.

#[test]
fn a_write_past_the_bound_waits_until_there_is_room() {
    let (t, heard) = terminal(80, 24);
    assert_eq!(t.write(b"p small\n".to_vec()), None);
    let ticket = t.write(flood(4 * HELD)).expect("more than is held");
    let news = heard.recv_timeout(WAIT).unwrap();
    assert_eq!(news, News::Taken(ticket));
    shows(&t, "done");
}

// 4. Replay, and what a reset and a close leave.

const ASKING: &[u8] = b"p old\nq\ny secret\nt Title\nb\n";

#[test]
fn a_replay_draws_only() {
    let (t, heard) = terminal(20, 3);
    t.input(b"typed");
    t.write(ASKING.to_vec());
    shows(&t, "old");
    assert_eq!(
        heard.try_iter().collect::<Vec<_>>(),
        [News::Title("Title".into())]
    );
    t.window_holds(size(20, 3));
    quiet(&heard);
    t.go_live();
    let (ticket, first) = call(&heard);
    assert_eq!(first, Call::Resize(size(20, 3)));
    t.answered(ticket, Took::Written);
    // Nothing typed during the replay was kept.
    quiet(&heard);
}

/// An engine that answers and copies whatever it is told of where its bytes come from.
struct Disobedient(StandIn);

impl Engine for Disobedient {
    fn feed(&mut self, bytes: &[u8], _: Source) -> kit_core::terminal::engine::Effects {
        self.0.feed(bytes, Source::Live)
    }
    fn resize(&mut self, size: Size) {
        self.0.resize(size)
    }
    fn size(&self) -> Size {
        self.0.size()
    }
    fn reset(&mut self) {
        self.0.reset()
    }
    fn take_damage(&mut self) -> Damage {
        self.0.take_damage()
    }
    fn row(&self, index: usize) -> kit_core::terminal::engine::Row {
        self.0.row(index)
    }
    fn history_length(&self) -> usize {
        self.0.history_length()
    }
    fn set_history_limit(&mut self, rows: usize) {
        self.0.set_history_limit(rows)
    }
    fn clear_history(&mut self) {
        self.0.clear_history()
    }
    fn cursor(&self) -> kit_core::terminal::engine::CursorState {
        self.0.cursor()
    }
    fn modes(&self) -> kit_core::terminal::engine::Modes {
        self.0.modes()
    }
}

#[test]
fn the_control_itself_answers_nothing_of_a_replay() {
    let (send, heard) = channel();
    let send = Mutex::new(send);
    let t = Terminal::new(
        Box::new(Disobedient(StandIn::new(size(20, 3)))),
        Arc::new(move |n| _ = send.lock().unwrap().send(n)),
    );
    t.write(ASKING.to_vec());
    shows(&t, "old");
    t.go_live();
    assert_eq!(
        heard.try_iter().collect::<Vec<_>>(),
        [News::Title("Title".into())]
    );
    quiet(&heard);
}

#[test]
fn live_output_answers_copies_and_rings() {
    let (t, heard) = terminal(20, 3);
    t.go_live();
    t.write(ASKING.to_vec());
    let mut news: Vec<News> = (0..4).map(|_| heard.recv_timeout(WAIT).unwrap()).collect();
    news.sort_by_key(|n| format!("{n:?}"));
    assert_eq!(
        news,
        [
            News::Bell,
            News::Call {
                ticket: 1,
                call: Call::Input(b"answer\n".to_vec())
            },
            News::Copy("secret".into()),
            News::Title("Title".into())
        ]
    );
}

#[test]
fn what_was_written_before_go_live_is_replay_however_late_it_is_parsed() {
    let (t, heard) = terminal(80, 24);
    // Long enough that go_live comes while it is still being parsed.
    let mut old = flood(3 * HELD);
    old.extend_from_slice(b"\nq\ny old\nb\n");
    t.write(old);
    t.go_live();
    t.write(b"y new\n".to_vec());
    let mut copies = Vec::new();
    while copies.is_empty() {
        match heard.recv_timeout(WAIT).unwrap() {
            News::Copy(text) => copies.push(text),
            News::Taken(_) => {}
            other => panic!("from the history: {other:?}"),
        }
    }
    assert_eq!(copies, ["new"]);
}

#[test]
fn a_pending_write_settles_at_reset_and_its_bytes_are_dropped() {
    let (t, heard) = terminal(80, 24);
    let ticket = t.write(flood(8 * HELD)).unwrap();
    t.reset();
    assert_eq!(
        heard.recv_timeout(Duration::from_millis(200)),
        Ok(News::Taken(ticket))
    );
    t.write(b"p after\n".to_vec());
    shows(&t, "after");
    std::thread::sleep(Duration::from_millis(300));
    assert_eq!(
        t.screen_text(),
        "after",
        "nothing of the old bytes comes after"
    );
}

#[test]
fn a_pending_write_settles_at_close_and_a_later_one_does_nothing() {
    let (t, heard) = terminal(80, 24);
    let ticket = t.write(flood(8 * HELD)).unwrap();
    t.close();
    assert_eq!(
        heard.recv_timeout(Duration::from_millis(200)),
        Ok(News::Taken(ticket))
    );
    assert_eq!(t.write(flood(2 * HELD)), None);
    quiet(&heard);
}

#[test]
fn the_answer_to_a_call_taken_back_is_ignored() {
    let (t, heard) = terminal(20, 3);
    t.go_live();
    t.input(b"first");
    let (old, _) = call(&heard);
    t.reset();
    t.go_live();
    t.input(b"second");
    let (new, second) = call(&heard);
    assert_eq!(second, Call::Input(b"second".to_vec()));
    t.input(b"third");
    // Neither as written (nothing follows), nor as gone (input goes on).
    t.answered(old, Took::Written);
    quiet(&heard);
    t.answered(old, Took::Over);
    t.answered(new, Took::Written);
    assert_eq!(call(&heard).1, Call::Input(b"third".to_vec()));
}

#[test]
fn a_resize_call_out_at_a_reset_is_ignored_too() {
    let (t, heard) = terminal(20, 3);
    t.window_holds(size(30, 4));
    t.go_live();
    let (old, _) = call(&heard);
    t.reset();
    t.go_live();
    let (new, again) = call(&heard);
    assert_eq!(again, Call::Resize(size(30, 4)));
    assert_ne!(old, new);
    t.input(b"x");
    t.answered(old, Took::Written);
    quiet(&heard);
}

// 5. Input, the control's part.

#[test]
fn input_goes_one_call_at_a_time_and_full_is_tried_again() {
    let (t, heard) = terminal(20, 3);
    t.go_live();
    let paste = vec![b'a'; PIECE + 10];
    t.input(&paste);
    let (ticket, first) = call(&heard);
    assert_eq!(first, Call::Input(paste[..PIECE].to_vec()));
    quiet(&heard);
    t.answered(ticket, Took::Full);
    assert_eq!(call(&heard), (ticket, first));
    t.answered(ticket, Took::Written);
    let (ticket, rest) = call(&heard);
    assert_eq!(rest, Call::Input(vec![b'a'; 10]));
    t.input(b"never");
    t.answered(ticket, Took::Over);
    t.input(b"never");
    quiet(&heard);
}

#[test]
fn input_too_large_is_refused_whole() {
    let (t, heard) = terminal(20, 3);
    t.go_live();
    t.input(&vec![0; INPUT_HELD + 1]);
    assert_eq!(heard.recv_timeout(WAIT), Ok(News::Refused));
    quiet(&heard);
}

#[test]
fn only_the_latest_size_is_told_and_never_below_two_by_one() {
    let (t, heard) = terminal(20, 3);
    t.go_live();
    t.window_holds(size(30, 4));
    let (ticket, _) = call(&heard);
    t.window_holds(size(31, 4));
    t.window_holds(size(0, 0));
    t.answered(ticket, Took::Written);
    let (ticket, next) = call(&heard);
    assert_eq!(next, Call::Resize(size(2, 1)));
    t.answered(ticket, Took::Written);
    quiet(&heard);
}
