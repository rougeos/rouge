//! The terminal control's own part (kit_core::terminal), over the scripted stand-in.

use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::mpsc::{Receiver, channel};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use kit_core::terminal::control::{HELD, INPUT_HELD, PIECE};
use kit_core::terminal::engine::{Engine, Ink, Row, Source, Underline};
use kit_core::terminal::screen::Screen;
use kit_core::terminal::stand_in::StandIn;
use kit_core::terminal::{Call, News, Size, Terminal, Took, palette};

const WAIT: Duration = Duration::from_secs(20);

fn size(columns: u16, rows: u16) -> Size {
    Size { columns, rows }
}

fn terminal(columns: u16, rows: u16) -> (Terminal, Receiver<News>) {
    let (send, heard) = channel();
    let send = Mutex::new(send);
    let t = Terminal::new(
        Box::new(StandIn::new(size(columns, rows))),
        Arc::new(move |_, n| _ = send.lock().unwrap().send(n)),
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

/// The rows of the view that the engine gives as changed.
fn changes(e: &mut StandIn) -> Vec<(u16, Row)> {
    let mut all = Vec::new();
    e.read_changes(&mut Row::default(), &mut |at, row| all.push((at, row.clone())));
    all
}

// 1. The engine's side and the stand-in.

#[test]
fn stand_in_prints_wide_letters_marks_and_styles() {
    let mut e = StandIn::new(size(8, 2));
    e.feed("s bold fg=1 under=curly ul=#ff8000\np a世e\u{301}\n".as_bytes(), Source::Live);
    let row = changes(&mut e).remove(0).1;
    assert_eq!(row.cells().map(|(_, c)| c.width).collect::<Vec<_>>(), [1, 2, 0, 1, 1, 1, 1, 1]);
    assert_eq!(row.cells().nth(3).unwrap().0, "e\u{301}");
    assert_eq!(row.line(), "a世e\u{301}");
    let s = row.cells().nth(1).unwrap().1.style;
    assert!(s.is_bold && s.fg == Ink::Indexed(1) && s.underline == Underline::Curly && s.underline_ink == Ink::Rgb(255, 128, 0));
}

#[test]
fn stand_in_wraps_scrolls_into_history_and_keeps_half_lines() {
    let mut e = StandIn::new(size(4, 2));
    e.feed(b"p abc", Source::Live);
    assert_eq!(e.line(0).0, "");
    e.feed(b"def\nn\np g\n", Source::Live);
    assert_eq!(e.history_length(), 1);
    assert_eq!(e.line(0), ("abcd".into(), true));
    assert_eq!((e.line(1).0, e.line(2).0), ("ef".into(), "g".into()));
}

#[test]
fn stand_in_says_what_changed_and_scrolls_its_view() {
    let mut e = StandIn::new(size(8, 3));
    let rows = |e: &mut StandIn| changes(e).into_iter().map(|(at, row)| (at, row.line())).collect::<Vec<(u16, String)>>();
    let are = |all: &[(u16, &str)]| all.iter().map(|(at, t)| (*at, (*t).to_owned())).collect::<Vec<_>>();
    assert_eq!(rows(&mut e).len(), 3);
    e.feed(b"m 0 1\np x\n", Source::Live);
    assert_eq!(rows(&mut e), are(&[(0, ""), (1, "x")]));
    assert_eq!(rows(&mut e), are(&[]));
    e.feed(b"n\np y\nn\np z\n", Source::Live);
    e.scroll(9);
    assert_eq!((e.scrolled(), e.cursor().is_visible), (1, false));
    assert_eq!(rows(&mut e), are(&[(0, ""), (1, "x"), (2, "y")]));
    // New output leaves a scrolled view on its rows.
    e.feed(b"n\np w\n", Source::Live);
    assert_eq!(rows(&mut e)[1].1, "x");
}

// 2. What a drawing builds again, and the colors.

#[test]
fn only_changed_rows_are_built_again() {
    let (t, _heard) = terminal(10, 4);
    let mut screen = Screen::default();
    let built = AtomicUsize::new(0);
    let mut draw = |look| {
        built.store(0, Ordering::Relaxed);
        screen.draw(&t, look, |row, cursor| {
            built.fetch_add(1, Ordering::Relaxed);
            (row.line(), cursor.is_some())
        });
        built.load(Ordering::Relaxed)
    };
    t.write(b"p one\nn\np two\n".to_vec());
    shows(&t, "one\ntwo");
    assert_eq!(draw(1), 4);
    assert_eq!(draw(1), 0);
    t.write(b"p !\n".to_vec());
    shows(&t, "one\ntwo!");
    assert_eq!(draw(1), 1);
    // The cursor moves: the row it leaves and the row it comes to.
    t.write(b"m 0 3\n".to_vec());
    until(|| draw(1) == 2);
    assert_eq!(draw(2), 4, "another look builds every row");
}

#[test]
fn colors_follow_the_look_and_inverse_swaps_them() {
    let mut style = kit_core::terminal::engine::CellStyle {
        fg: Ink::Indexed(2),
        ..Default::default()
    };
    assert_ne!(
        palette::paint(&style, false).text,
        palette::paint(&style, true).text
    );
    assert_eq!(palette::paint(&style, false).background, None);
    style.is_inverse = true;
    let p = palette::paint(&style, false);
    assert_eq!(p.text, palette::background(false));
    assert_eq!(
        p.background,
        Some(
            palette::paint(
                &kit_core::terminal::engine::CellStyle {
                    fg: Ink::Indexed(2),
                    ..Default::default()
                },
                false
            )
            .text
        )
    );
    style.is_inverse = false;
    style.is_hidden = true;
    assert_eq!(palette::paint(&style, true).text, palette::background(true));
}

/// WCAG's contrast of two opaque colors.
fn contrast(a: kit_core::style::Color, b: kit_core::style::Color) -> f32 {
    let light = |c: kit_core::style::Color| {
        let linear = |v: u8| {
            let v = f32::from(v) / 255.0;
            if v <= 0.04045 { v / 12.92 } else { ((v + 0.055) / 1.055).powf(2.4) }
        };
        0.2126 * linear(c.r) + 0.7152 * linear(c.g) + 0.0722 * linear(c.b)
    };
    let (x, y) = (light(a), light(b));
    (x.max(y) + 0.05) / (x.min(y) + 0.05)
}

#[test]
fn the_ground_is_the_content_panels_and_the_dark_colors_read_on_it() {
    let ground = palette::background(true);
    assert_eq!(ground, kit_core::style::Color::rgb(0x040404));
    assert_eq!(palette::background(false), kit_core::style::Color::rgb(0xffffff));
    assert!(contrast(palette::text(true), ground) >= 4.5);
    for n in 0..16 {
        let color = palette::paint(&kit_core::terminal::engine::CellStyle { fg: Ink::Indexed(n), ..Default::default() }, true).text;
        // Black is meant to be faint, and bright black is a program's gray for what matters less.
        let least = match n {
            0 => 1.8,
            8 => 4.2,
            _ => 4.5,
        };
        assert!(contrast(color, ground) >= least, "color {n}: {}", contrast(color, ground));
    }
    // What a program names itself is its own, whatever the ground.
    let named = |fg| palette::paint(&kit_core::terminal::engine::CellStyle { fg, ..Default::default() }, true).text;
    assert_eq!(named(Ink::Indexed(208)), kit_core::style::Color::rgb(0xff8700));
    assert_eq!(named(Ink::Rgb(22, 23, 27)), kit_core::style::Color::rgb(0x16171b));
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

#[test]
fn a_flood_leaves_the_drawing_thread_free() {
    let (t, _heard) = terminal(80, 24);
    let wakes = Arc::new(AtomicUsize::new(0));
    let count = wakes.clone();
    t.set_wake(Arc::new(move || _ = count.fetch_add(1, Ordering::SeqCst)));
    let script = flood(16 * HELD);
    let bytes = script.len();
    let mut screen = Screen::default();
    let began = Instant::now();
    t.write(script);
    let written = began.elapsed();
    let (mut longest, mut draws) = (Duration::ZERO, 0);
    while t.screen_text() != "done" {
        let at = Instant::now();
        screen.draw(&t, 1, |row, _| row.line());
        longest = longest.max(at.elapsed());
        draws += 1;
        assert!(began.elapsed() < Duration::from_secs(120));
        std::thread::sleep(Duration::from_millis(16));
    }
    println!(
        "flood: {bytes} bytes in {:?}, write returned in {written:?}, {draws} drawings, longest {longest:?}, {} wakes",
        began.elapsed(),
        wakes.load(Ordering::SeqCst)
    );
    assert!(written < Duration::from_millis(100), "write does not parse");
    assert!(draws > 2, "drawn while it came");
    assert!(
        longest < Duration::from_millis(100),
        "a drawing waited {longest:?}"
    );
    // One wake a drawing, however much arrived.
    assert!(wakes.load(Ordering::SeqCst) <= draws + 2);
}

// 4. Replay, and what a reset and a close leave.

const ASKING: &[u8] = b"p old\nq\ny secret\nt Title\nb\n";

#[test]
fn a_replay_draws_only() {
    let (t, heard) = terminal(20, 3);
    t.input(b"typed");
    t.write(ASKING.to_vec());
    shows(&t, "old");
    // (Told just after the screen shows it.)
    assert_eq!(heard.recv_timeout(WAIT), Ok(News::Title("Title".into())));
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
    fn read_changes(&mut self, row: &mut Row, changed: &mut dyn FnMut(u16, &Row)) {
        self.0.read_changes(row, changed)
    }
    fn damage_all(&mut self) {
        self.0.damage_all()
    }
    fn scroll(&mut self, rows: isize) {
        self.0.scroll(rows)
    }
    fn scrolled(&self) -> usize {
        self.0.scrolled()
    }
    fn line(&self, index: usize) -> (String, bool) {
        self.0.line(index)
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
        Arc::new(move |_, n| _ = send.lock().unwrap().send(n)),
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
    t.focus(true);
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
fn a_copy_is_taken_only_from_the_terminal_that_has_the_keyboard() {
    let (t, heard) = terminal(20, 3);
    t.go_live();
    // Never given it, then had it and lost it.
    for has_had in [false, true] {
        if has_had {
            t.focus(true);
            t.focus(false);
        }
        t.write(b"y away\nb\n".to_vec());
        assert_eq!(heard.recv_timeout(WAIT).unwrap(), News::Bell, "had it: {has_had}");
        std::thread::sleep(Duration::from_millis(300));
    }
    t.focus(true);
    t.write(b"y here\n".to_vec());
    assert_eq!(heard.recv_timeout(WAIT).unwrap(), News::Copy("here".into()));
}

#[test]
fn what_was_written_before_go_live_is_replay_however_late_it_is_parsed() {
    let (t, heard) = terminal(80, 24);
    t.focus(true);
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

#[test]
fn a_new_drawing_of_a_drawn_terminal_gets_every_row() {
    let (t, _heard) = terminal(10, 2);
    t.write(b"p one\n".to_vec());
    shows(&t, "one");
    Screen::default().draw(&t, 1, |row, _| row.line());
    assert_eq!(Screen::default().draw(&t, 1, |row, _| row.line()).rows, ["one", ""]);
}

#[test]
fn a_screen_that_shrinks_gives_up_its_blank_rows_first() {
    let mut e = StandIn::new(size(8, 4));
    e.feed(b"p one\nn\np two\n", Source::Live);
    e.resize(size(8, 2));
    assert_eq!((e.history_length(), e.line(0).0, e.line(1).0), (0, "one".into(), "two".into()));
}

#[test]
fn a_row_that_only_moved_is_not_built_again() {
    let (t, _heard) = terminal(20, 10);
    let script: String = (0..30).map(|n| format!("p line {n}\nn\n")).collect();
    t.write(script.into_bytes());
    until(|| t.screen_text().ends_with("line 29"));
    let mut screen = Screen::default();
    let mut draw = || {
        let mut built = 0;
        let shown = screen.draw(&t, 1, |row, _| {
            built += 1;
            row.line()
        });
        (built, shown.rows)
    };
    assert_eq!(draw().0, 10);
    // A line more: the screen moves up by one.
    t.write(b"p line 30\nn\n".to_vec());
    until(|| t.screen_text().ends_with("line 30"));
    let (built, rows) = draw();
    assert!(built <= 2, "built {built}");
    assert_eq!(rows[..9], (22..31).map(|n| format!("line {n}")).collect::<Vec<_>>()[..]);
}

/// Not a check: what scrolling costs the control, apart from the drawing itself.
#[test]
fn figures_for_scrolling() {
    let (t, _heard) = terminal(120, 40);
    let mut script = Vec::new();
    for n in 0..10_000 {
        script.extend_from_slice(format!("s fg={}\np line {n} of the history, héllo 世界, with a few more letters on it to fill the row\nn\n", n % 16).as_bytes());
    }
    t.write(script);
    until(|| t.screen_text().contains("line 9999"));
    let mut screen = Screen::default();
    screen.draw(&t, 1, |row, _| row.line());
    for by in [1, 40] {
        let (mut built, began) = (0, Instant::now());
        for _ in 0..100 {
            t.scroll(by);
            screen.draw(&t, 1, |row, _| {
                built += 1;
                row.line()
            });
        }
        println!("scroll by {by}: {:?} a frame, {} rows built a frame", began.elapsed() / 100, built / 100);
    }
}

#[test]
fn news_carries_the_reset_it_was_made_after() {
    let (send, heard) = channel();
    let send = Mutex::new(send);
    let shared: Arc<Mutex<Option<Arc<Terminal>>>> = Arc::default();
    let at_first = shared.clone();
    // The app resets as the first piece of one batch of news reaches it: the rest of the batch is
    // on its way, and must still say that it is old.
    let t = Arc::new(Terminal::new(
        Box::new(StandIn::new(size(20, 3))),
        Arc::new(move |reset, news| {
            let after = at_first.lock().unwrap().take().map(|t| t.reset());
            _ = send.lock().unwrap().send((reset, after, news));
        }),
    ));
    t.go_live();
    t.focus(true);
    *shared.lock().unwrap() = Some(t.clone());
    t.write(ASKING.to_vec());
    let news: Vec<(u64, Option<u64>, News)> = (0..4).map(|_| heard.recv_timeout(WAIT).unwrap()).collect();
    let after = news[0].1.unwrap();
    assert!(news.iter().all(|(reset, _, _)| *reset < after), "{news:?}");
}
