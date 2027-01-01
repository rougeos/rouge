//! The terminal control's own part (kit_core::terminal), over the scripted stand-in.

use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::mpsc::{Receiver, channel};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use kit_core::terminal::control::{HELD, INPUT_HELD, PIECE};
use kit_core::terminal::engine::{Button, Engine, Ink, KeyMods, KeyName, KeyPress, MouseEvent, Pointer, Row, Select, Source, Underline, Unit};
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
    // The view's size is news for the app, not for the program (`the_views_size_...`).
    assert_eq!(heard.try_iter().filter(|n| !matches!(n, News::Measured(_))).collect::<Vec<_>>(), []);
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

// 6. What a second reading asked for.

/// The stand-in with hooks: a link on every cell, something done as a key is encoded, and a
/// fault where the test asks for one.
#[derive(Default)]
struct Hooks {
    link: Option<String>,
    on_key: Option<Box<dyn FnMut() + Send>>,
    is_reset_failing: bool,
}

struct Hooked(StandIn, Arc<Mutex<Hooks>>);

impl Engine for Hooked {
    fn feed(&mut self, bytes: &[u8], source: Source) -> kit_core::terminal::engine::Effects {
        assert!(!bytes.starts_with(b"fault"), "a fault the test asked for");
        self.0.feed(bytes, source)
    }
    fn resize(&mut self, size: Size) {
        self.0.resize(size)
    }
    fn size(&self) -> Size {
        self.0.size()
    }
    fn reset(&mut self) {
        let fails = self.1.lock().unwrap().is_reset_failing;
        assert!(!fails, "a fault the test asked for");
        self.1.lock().unwrap().link = None;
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
    fn key(&mut self, _: KeyPress) -> Vec<u8> {
        let hook = self.1.lock().unwrap().on_key.take();
        if let Some(mut hook) = hook {
            hook();
        }
        b"k".to_vec()
    }
    fn link_at(&mut self, _: u16, _: u16) -> Option<String> {
        self.1.lock().unwrap().link.clone()
    }
}

struct Held {
    t: Arc<Terminal>,
    heard: Receiver<News>,
    hooks: Arc<Mutex<Hooks>>,
    /// Lets the parser go on after it said a title.
    release: std::sync::mpsc::Sender<()>,
}

/// A terminal whose parser stays where it says a title until it is let go: what comes meanwhile
/// comes before it has parsed anything more.
fn held(columns: u16, rows: u16) -> Held {
    let (send, heard) = channel();
    let (release, wait) = channel::<()>();
    let (send, wait) = (Mutex::new(send), Mutex::new(wait));
    let hooks: Arc<Mutex<Hooks>> = Arc::default();
    let t = Arc::new(Terminal::new(
        Box::new(Hooked(StandIn::new(size(columns, rows)), hooks.clone())),
        Arc::new(move |_, news| {
            let is_title = matches!(news, News::Title(_));
            _ = send.lock().unwrap().send(news);
            if is_title {
                _ = wait.lock().unwrap().recv_timeout(WAIT);
            }
        }),
    ));
    Held { t, heard, hooks, release }
}

/// What is heard up to the program's bell, which comes after its copy.
fn until_bell(heard: &Receiver<News>) -> Vec<News> {
    let mut all = Vec::new();
    loop {
        match heard.recv_timeout(WAIT).expect("a bell") {
            News::Bell => return all,
            News::Taken(_) => {}
            news => all.push(news),
        }
    }
}

#[test]
fn a_copy_written_without_the_keyboard_stays_dropped_when_it_comes() {
    let (t, heard) = terminal(80, 24);
    t.go_live();
    let mut output = flood(3 * HELD);
    output.extend_from_slice(b"\ny away\nb\n");
    t.write(output);
    t.focus(true);
    assert_eq!(until_bell(&heard), []);
}

#[test]
fn after_a_reset_nothing_of_the_old_session_is_read() {
    let h = held(20, 3);
    h.hooks.lock().unwrap().link = Some("https://example.org/".into());
    h.t.go_live();
    h.t.write(b"p old\nt held\n".to_vec());
    assert_eq!(h.heard.recv_timeout(WAIT), Ok(News::Title("held".into())));
    // The parser is still there: it has not come to the reset.
    h.t.reset();
    assert_eq!(h.t.screen_text(), "");
    assert!(!h.t.open_link(0, 0));
    h.release.send(()).unwrap();
}

#[test]
fn a_new_session_starts_at_the_views_size() {
    let (t, _heard) = terminal(20, 3);
    t.window_holds(size(20, 3));
    t.set_size(size(40, 5));
    until(|| t.size() == size(40, 5));
    t.reset();
    assert_eq!(t.size(), size(20, 3));
}

#[test]
fn a_session_size_holds_past_go_live_and_the_first_layout() {
    let (t, _heard) = terminal(20, 3);
    t.set_size(size(40, 5));
    t.write(b"p old\n".to_vec());
    t.window_holds(size(30, 4));
    t.go_live();
    t.write(b"p !\n".to_vec());
    shows(&t, "old!");
    assert_eq!(t.size(), size(40, 5));
    t.window_holds(size(31, 4));
    until(|| t.size() == size(31, 4));
}

#[test]
fn a_key_encoded_before_a_reset_is_not_sent_after_it() {
    let h = held(20, 3);
    h.t.go_live();
    let t = Arc::downgrade(&h.t);
    h.hooks.lock().unwrap().on_key = Some(Box::new(move || {
        let t = t.upgrade().unwrap();
        t.reset();
        t.go_live();
    }));
    h.t.key(KeyPress { key: KeyName::Enter, mods: KeyMods::default(), is_repeat: false });
    quiet(&h.heard);
}

#[test]
fn a_closed_terminal_opens_no_link() {
    let h = held(20, 3);
    h.hooks.lock().unwrap().link = Some("https://example.org/".into());
    h.t.close();
    assert!(!h.t.open_link(0, 0));
    quiet(&h.heard);
}

#[test]
fn nothing_goes_to_the_program_before_the_replay_is_parsed() {
    let h = held(20, 3);
    h.t.window_holds(size(20, 3));
    assert_eq!(h.heard.recv_timeout(WAIT), Ok(News::Measured(size(20, 3))));
    h.t.write(b"t held\n".to_vec());
    assert_eq!(h.heard.recv_timeout(WAIT), Ok(News::Title("held".into())));
    h.t.write(b"p more\n".to_vec());
    h.t.go_live();
    h.t.input(b"early");
    h.t.window_holds(size(21, 3));
    assert!(h.t.is_replaying());
    quiet(&h.heard);
    h.release.send(()).unwrap();
    let (ticket, first) = call(&h.heard);
    assert_eq!(first, Call::Resize(size(21, 3)));
    h.t.answered(ticket, Took::Written);
    // What was typed meanwhile was not kept.
    quiet(&h.heard);
    assert!(!h.t.is_replaying());
}

#[test]
fn a_row_under_the_cursor_keeps_it_when_it_becomes_like_another() {
    let (t, _heard) = terminal(10, 3);
    t.write(b"p ab\nm 0 1\n".to_vec());
    shows(&t, "ab");
    let mut screen = Screen::default();
    let mut draw = || screen.draw(&t, 1, |row, cursor| (row.line(), cursor.is_some())).rows;
    assert_eq!(draw()[1], (String::new(), true));
    t.write(b"p ab\nm 0 1\n".to_vec());
    shows(&t, "ab\nab");
    assert_eq!(draw()[..2], [("ab".to_owned(), false), ("ab".to_owned(), true)]);
}

/// A screen of `rows` lines that differ in their last letters only, and more in the history.
fn alike(t: &Terminal, columns: u16, rows: u16) {
    let same = "x".repeat(usize::from(columns) - 6);
    let script: String = (0..u32::from(rows) * 2).map(|n| format!("p {same}{n:05}\nn\n")).collect();
    t.write(script.into_bytes());
    let last = format!("{:05}", u32::from(rows) * 2 - 1);
    until(|| t.screen_text().ends_with(&last));
}

#[test]
fn a_large_screen_of_rows_alike_is_drawn_in_a_moment() {
    let (t, _heard) = terminal(300, 1000);
    alike(&t, 300, 1000);
    let mut screen = Screen::default();
    screen.draw(&t, 1, |row, _| row.line().len());
    t.scroll(1);
    let began = Instant::now();
    screen.draw(&t, 1, |row, _| row.line().len());
    assert!(began.elapsed() < Duration::from_millis(1500), "a frame took {:?}", began.elapsed());
}

/// Not a check: what a frame costs the control when a full screen changes, apart from drawing.
#[test]
#[ignore = "figures, for a release build"]
fn figures_for_a_full_screen() {
    for (columns, rows, frames) in [(200, 60, 200), (1000, 1000, 3)] {
        let (t, _heard) = terminal(columns, rows);
        alike(&t, columns, rows);
        let mut screen = Screen::default();
        screen.draw(&t, 1, |row, _| row.line().len());
        for (what, look_moves) in [("a line scrolled", false), ("all built anew", true)] {
            let mut took = Duration::ZERO;
            for n in 0..frames {
                t.scroll(if n % 2 == 0 { 1 } else { -1 });
                let look = if look_moves { 2 + n % 2 } else { 1 };
                let began = Instant::now();
                screen.draw(&t, look, |row, _| row.line().len());
                took += began.elapsed();
            }
            println!("FIGURE {columns}x{rows}, {what}: {:?} a frame", took / frames as u32);
        }
    }
}

#[test]
fn titles_lose_controls_direction_marks_and_line_separators() {
    let (t, heard) = terminal(20, 3);
    t.write("t a\u{202E}b\u{2028}c\u{2029}d\u{2067}e\u{200F}f\u{61C}g\u{9}h 👨\u{200D}👩\n".as_bytes().to_vec());
    assert_eq!(heard.recv_timeout(WAIT), Ok(News::Title("abcdefgh 👨\u{200D}👩".into())));
}

#[test]
fn only_web_and_mail_links_reach_the_app() {
    let h = held(20, 3);
    let open = |address: String| {
        h.hooks.lock().unwrap().link = Some(address.clone());
        let is_open = h.t.open_link(0, 0);
        assert_eq!(h.heard.try_iter().collect::<Vec<_>>(), if is_open { vec![News::Link(address)] } else { vec![] });
        is_open
    };
    for good in ["http://example.org/", "https://example.org/a?b#c", "HTTPS://example.org/", "mailto:a@example.org"] {
        assert!(open(good.to_owned()), "{good}");
    }
    let long = format!("https://example.org/{}", "a".repeat(2048));
    for other in ["file:///tmp/a", "javascript:alert(1)", "ssh://example.org", "smb://example.org/a", "example.org", "https", "httpsx://example.org", "https://a\u{202E}b", "https://a\u{2028}b", "https://a\nb", &long] {
        assert!(!open(other.to_owned()), "{other:?}");
    }
}

#[test]
fn answers_have_their_room_again_once_they_are_sent() {
    let (t, heard) = terminal(20, 3);
    t.go_live();
    t.input(b"first");
    let (first, _) = call(&heard);
    // Answers up to their room, and typed input behind them.
    let asks = "q\n".repeat((64 << 10) / "answer\n".len());
    t.write(format!("{asks}p asked\nt asked\n").into_bytes());
    // A title, not the screen: it is told once the answers before it are queued.
    assert_eq!(heard.recv_timeout(WAIT).expect("the title"), News::Title("asked".into()));
    t.input(&vec![b'a'; 4 * PIECE]);
    t.answered(first, Took::Written);
    let mut answered = 0;
    loop {
        let (ticket, Call::Input(bytes)) = call(&heard) else { panic!("input") };
        if bytes[0] == b'a' && bytes[1] == b'a' {
            // The answers are out, most of what was typed still waits.
            t.write(b"q\np again\n".to_vec());
            shows(&t, "askedagain");
            t.answered(ticket, Took::Written);
            break;
        }
        answered += bytes.len();
        t.answered(ticket, Took::Written);
    }
    assert!(answered > 60 << 10, "{answered}");
    let mut rest = Vec::new();
    while !rest.ends_with(b"answer\n") {
        let (ticket, Call::Input(bytes)) = call(&heard) else { panic!("input") };
        rest.extend(bytes);
        t.answered(ticket, Took::Written);
    }
}

#[test]
fn a_fault_of_the_engine_settles_every_write() {
    let h = held(20, 3);
    h.t.go_live();
    let mut output = b"fault".to_vec();
    output.extend(flood(3 * HELD));
    let ticket = h.t.write(output).expect("more than is held");
    assert_eq!(h.heard.recv_timeout(Duration::from_secs(2)), Ok(News::Taken(ticket)));
    assert_eq!(h.t.write(flood(3 * HELD)), None);
}

#[test]
fn a_reset_that_fails_settles_every_write() {
    let h = held(20, 3);
    h.t.go_live();
    h.hooks.lock().unwrap().is_reset_failing = true;
    h.t.reset();
    until(|| h.t.write(flood(3 * HELD)).is_none());
}

#[test]
fn a_new_session_rings_at_once() {
    let (t, heard) = terminal(20, 3);
    for _ in 0..2 {
        t.reset();
        t.go_live();
        t.write(b"b\n".to_vec());
        assert_eq!(heard.recv_timeout(Duration::from_secs(2)), Ok(News::Bell));
    }
}

// A terminal that no view shows.

#[test]
fn output_is_parsed_without_a_view_and_every_write_settles() {
    let (t, heard) = terminal(20, 5);
    t.go_live();
    t.set_view(false);
    let ticket = t.write(flood(HELD + 1000)).expect("more than is held");
    loop {
        if heard.recv_timeout(WAIT).expect("the write") == News::Taken(ticket) {
            break;
        }
    }
    shows(&t, "done");
}

#[test]
fn an_answer_goes_out_without_a_view_once_and_none_waits_for_one() {
    let (t, heard) = terminal(20, 5);
    t.go_live();
    t.set_view(false);
    t.write(b"q\n".to_vec());
    let (ticket, sent) = call(&heard);
    assert_eq!(sent, Call::Input(b"answer\n".to_vec()));
    t.answered(ticket, Took::Written);
    t.set_view(true);
    quiet(&heard);
}

#[test]
fn the_title_and_the_bell_are_told_without_a_view_and_a_copy_is_not() {
    let (t, heard) = terminal(20, 5);
    t.focus(true);
    t.go_live();
    t.set_view(false);
    t.write(b"y secret\nt hidden\nb\n".to_vec());
    let mut told: Vec<News> = (0..2).map(|_| heard.recv_timeout(WAIT).expect("news")).collect();
    told.sort_by_key(|n| format!("{n:?}"));
    assert_eq!(told, [News::Bell, News::Title("hidden".into())]);
    quiet(&heard);
}

#[test]
fn a_replay_without_a_view_is_silent_but_for_its_title() {
    let (t, heard) = terminal(20, 5);
    t.set_view(false);
    t.write(ASKING.to_vec());
    t.go_live();
    assert_eq!(heard.recv_timeout(WAIT).expect("the title"), News::Title("Title".into()));
    quiet(&heard);
}

#[test]
fn a_reset_drops_the_answers_that_wait() {
    let (t, heard) = terminal(20, 5);
    t.go_live();
    t.set_view(false);
    t.write(b"q\n".to_vec());
    let (first, _) = call(&heard);
    t.write(b"q\nt parsed\n".to_vec());
    assert_eq!(heard.recv_timeout(WAIT).expect("the title"), News::Title("parsed".into()));
    t.reset();
    t.go_live();
    t.answered(first, Took::Written);
    quiet(&heard);
}

#[test]
fn typed_input_that_waits_is_dropped_when_the_view_goes() {
    let (t, heard) = terminal(20, 5);
    t.go_live();
    t.input(b"typed");
    let (out, _) = call(&heard);
    t.input(b"waits");
    t.write(b"q\nt parsed\n".to_vec());
    assert_eq!(heard.recv_timeout(WAIT).expect("the title"), News::Title("parsed".into()));
    t.set_view(false);
    t.input(b"nobody typed this");
    // The call that was out stays out: nothing goes past it.
    quiet(&heard);
    t.answered(out, Took::Written);
    let (next, sent) = call(&heard);
    assert_eq!(sent, Call::Input(b"answer\n".to_vec()));
    t.answered(next, Took::Written);
    quiet(&heard);
}

#[test]
fn what_is_not_taken_after_the_view_went_is_tried_again_only_if_it_is_an_answer() {
    let (t, heard) = terminal(20, 5);
    t.go_live();
    t.input(b"typed");
    let (typed, _) = call(&heard);
    t.set_view(false);
    t.answered(typed, Took::Full);
    quiet(&heard);
    // As much when it already waits to be made again.
    t.set_view(true);
    t.input(b"typed");
    let (typed, _) = call(&heard);
    t.answered(typed, Took::Full);
    t.set_view(false);
    std::thread::sleep(Duration::from_millis(50));
    heard.try_iter().for_each(drop);
    quiet(&heard);
    t.write(b"q\n".to_vec());
    let (answer, sent) = call(&heard);
    assert_eq!(sent, Call::Input(b"answer\n".to_vec()));
    t.answered(answer, Took::Full);
    assert_eq!(call(&heard), (answer, sent));
}

#[test]
fn a_size_that_was_not_told_is_told_to_the_next_view() {
    let (t, heard) = terminal(20, 5);
    t.go_live();
    t.window_holds(size(30, 7));
    let (out, _) = call(&heard);
    let latest = t.set_view(false);
    assert!(out <= latest);
    t.answered(out, Took::Full);
    quiet(&heard);
    t.set_view(true);
    let (ticket, told) = call(&heard);
    assert!(ticket > latest);
    assert_eq!(told, Call::Resize(size(30, 7)));
}

/// A paste of more than one piece, marked as a program that asked for that gets it.
fn bracketed(of: char) -> Vec<u8> {
    format!("\x1b[200~{}\x1b[201~", of.to_string().repeat(PIECE + 10)).into_bytes()
}

/// A bracketed paste of more than one piece, the view gone while its first is out, and a question
/// of the program's waiting behind it. Gives the number of the first piece's call and what it held.
fn paste_whose_view_goes(t: &Terminal, heard: &Receiver<News>) -> (u64, Vec<u8>) {
    t.go_live();
    t.input(&bracketed('x'));
    let (ticket, Call::Input(first)) = call(heard) else { panic!("no paste") };
    t.set_view(false);
    t.write(b"q\nt asked\n".to_vec());
    assert_eq!(heard.recv_timeout(WAIT).expect("the title"), News::Title("asked".into()));
    (ticket, first)
}

#[test]
fn a_paste_that_has_begun_is_finished_before_anything_else() {
    let (t, heard) = terminal(20, 5);
    let (ticket, first) = paste_whose_view_goes(&t, &heard);
    t.answered(ticket, Took::Written);
    let (ticket, Call::Input(rest)) = call(&heard) else { panic!("no rest") };
    // A later piece that is not taken is tried again.
    t.answered(ticket, Took::Full);
    assert_eq!(call(&heard), (ticket, Call::Input(rest.clone())));
    t.answered(ticket, Took::Written);
    assert_eq!([first, rest].concat(), bracketed('x'));
    let (ticket, sent) = call(&heard);
    assert_eq!(sent, Call::Input(b"answer\n".to_vec()));
    t.answered(ticket, Took::Written);
    quiet(&heard);
}

#[test]
fn a_paste_of_which_nothing_was_taken_is_dropped_whole() {
    // Not taken after the view went, and waiting to be made again when it goes.
    for waits_as_the_view_goes in [false, true] {
        let (t, heard) = terminal(20, 5);
        let (mut ticket, _) = paste_whose_view_goes(&t, &heard);
        if waits_as_the_view_goes {
            t.set_view(true);
            t.answered(ticket, Took::Written);
            // The rest of that one, and then a second paste that is not taken.
            let (rest, _) = call(&heard);
            t.answered(rest, Took::Written);
            let (answer, _) = call(&heard);
            t.answered(answer, Took::Written);
            t.input(&bracketed('y'));
            ticket = call(&heard).0;
            t.answered(ticket, Took::Full);
            t.set_view(false);
            t.write(b"q\n".to_vec());
        } else {
            t.answered(ticket, Took::Full);
        }
        let (answer, sent) = loop {
            // A retry of the paste may have been told before the view went.
            let next = call(&heard);
            if next.0 != ticket {
                break next;
            }
            t.answered(ticket, Took::Full);
        };
        assert_eq!(sent, Call::Input(b"answer\n".to_vec()), "{waits_as_the_view_goes}");
        t.answered(answer, Took::Written);
        quiet(&heard);
    }
}

#[test]
fn a_reset_sends_nothing_more_of_a_paste_that_has_begun() {
    let (t, heard) = terminal(20, 5);
    let (ticket, _) = paste_whose_view_goes(&t, &heard);
    t.reset();
    t.go_live();
    t.answered(ticket, Took::Written);
    quiet(&heard);
}


/// The next news of any kind.
fn next(heard: &Receiver<News>) -> News {
    heard.recv_timeout(WAIT).expect("news")
}

#[test]
fn the_views_size_is_told_to_the_app_and_nothing_to_the_program_during_a_replay() {
    let (t, heard) = terminal(20, 3);
    t.window_holds(size(30, 4));
    assert_eq!(next(&heard), News::Measured(size(30, 4)));
    t.window_holds(size(31, 4));
    assert_eq!(next(&heard), News::Measured(size(31, 4)));
    quiet(&heard);
}

#[test]
fn a_view_of_no_size_is_no_measure() {
    let (t, heard) = terminal(20, 3);
    t.window_holds(size(0, 4));
    t.window_holds(size(30, 0));
    assert_eq!(heard.try_iter().collect::<Vec<_>>(), []);
}

/// Attached with the view's size: the session says it, and the program is not told it again.
#[test]
fn a_size_that_the_session_has_is_not_told_after_the_replay() {
    for (first, history) in [(true, false), (true, true), (false, false)] {
        let (t, heard) = terminal(20, 3);
        if first {
            t.window_holds(size(30, 4));
        }
        t.reset();
        t.set_size(size(30, 4));
        if history {
            // Still being parsed when go_live comes.
            t.write(flood(HELD / 2));
        }
        t.go_live();
        if !first {
            until(|| !t.is_replaying());
            t.window_holds(size(30, 4));
        }
        until(|| !t.is_replaying());
        std::thread::sleep(Duration::from_millis(100));
        let calls: Vec<_> = heard.try_iter().filter(|n| matches!(n, News::Call { .. })).collect();
        assert_eq!(calls, [], "laid out first: {first}, with history: {history}");
        // A change of the view is told as ever.
        t.window_holds(size(31, 4));
        assert_eq!(call(&heard).1, Call::Resize(size(31, 4)));
    }
}

#[test]
fn a_size_that_the_session_does_not_have_is_told_once_after_the_replay() {
    let (t, heard) = terminal(20, 3);
    t.window_holds(size(30, 4));
    t.set_size(size(40, 5));
    t.go_live();
    let (ticket, first) = call(&heard);
    assert_eq!(first, Call::Resize(size(30, 4)));
    t.answered(ticket, Took::Written);
    quiet(&heard);
}

/// An engine that keeps what was done to it, in order.
struct Recorded(StandIn, Arc<Mutex<Vec<String>>>);

impl Engine for Recorded {
    fn feed(&mut self, bytes: &[u8], source: Source) -> kit_core::terminal::engine::Effects {
        self.1.lock().unwrap().push(String::from_utf8_lossy(bytes).into_owned());
        self.0.feed(bytes, source)
    }
    fn resize(&mut self, size: Size) {
        self.1.lock().unwrap().push(format!("{}x{}", size.columns, size.rows));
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

/// Lines printed at 110, 87 and 80 columns and shown at 100: each is parsed at its own width, also
/// when the view changes while the history comes.
#[test]
fn the_sizes_of_a_replay_take_effect_in_order_and_a_view_change_waits_for_its_end() {
    let done: Arc<Mutex<Vec<String>>> = Arc::default();
    let t = Terminal::new(Box::new(Recorded(StandIn::new(size(80, 24)), done.clone())), Arc::new(|_, _| {}));
    t.window_holds(size(100, 30));
    t.reset();
    for (columns, line) in [(110, "p a\n"), (87, "p b\n"), (80, "p c\n")] {
        t.set_size(size(columns, 24));
        t.write(line.as_bytes().to_vec());
        if columns == 87 {
            until(|| done.lock().unwrap().last().is_some_and(|d| d == line));
            t.window_holds(size(101, 30));
        }
    }
    t.go_live();
    t.write(b"p d\n".to_vec());
    until(|| done.lock().unwrap().last().is_some_and(|d| d == "p d\n"));
    let done = done.lock().unwrap().clone();
    let from = done.iter().position(|d| d == "110x24").unwrap();
    assert_eq!(done[from..], ["110x24", "p a\n", "87x24", "p b\n", "80x24", "p c\n", "101x30", "p d\n"]);
}

#[test]
fn whether_something_is_selected_is_told_when_it_changes() {
    let (t, heard) = terminal(20, 3);
    t.go_live();
    let told = || heard.try_iter().filter(|n| matches!(n, News::Selection(_))).collect::<Vec<_>>();
    t.select(Select::Start { column: 0, row: 0, unit: Unit::Cell });
    assert_eq!(told(), [], "a press selects nothing");
    t.select(Select::Extend { column: 2, row: 0 });
    t.select(Select::Extend { column: 3, row: 0 });
    assert_eq!(told(), [News::Selection(true)], "a drag over more cells is one change");
    t.select(Select::Clear);
    assert_eq!(told(), [News::Selection(false)]);
    t.select(Select::All);
    assert_eq!(told(), [News::Selection(true)]);
    // A reset takes it without a word, and the next selection is told again.
    t.reset();
    t.select(Select::All);
    until(|| told().contains(&News::Selection(true)));
}

#[test]
fn a_program_that_asked_for_the_mouse_gets_a_press_while_it_can_be_reached() {
    let (t, heard) = terminal(20, 3);
    t.go_live();
    let press = MouseEvent { action: Pointer::Press, button: Some(Button::Right), column: 2, row: 1, mods: KeyMods::default() };
    assert!(!t.mouse(press), "the program asked for nothing");
    t.write(b"mode mouse on\np asked\n".to_vec());
    shows(&t, "asked");
    assert!(t.mouse(press));
    let (ticket, sent) = call(&heard);
    assert_eq!(sent, Call::Input(b"mouse press right 2 1\n".to_vec()));
    assert!(t.hears_input());
    t.answered(ticket, Took::Over);
    assert!(!t.hears_input());
}
