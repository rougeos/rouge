use std::fs::File;
use std::os::fd::IntoRawFd;
use std::sync::Arc;
use std::time::Duration;

use super::super::message::tests::{Chance, alone};
use super::super::message::{ADDRESS, Command, Life, ToApp, ToEngine, WORDS};
use super::super::{PAGES, Picture, Pixels, Plane, WAITING, WAITING_BYTES};
use super::*;
use kit_core::surface::{Cursor, Input, Layer, Mods, SurfaceSize};

type AppSide = Line<ToEngine, ToApp>;
type EngineSide = Line<ToApp, ToEngine>;

fn joined() -> (AppSide, EngineSide) {
    let (a, b) = pair().unwrap();
    (Line::new(a).unwrap(), Line::new(b).unwrap())
}

/// The framework's end, and the bare socket that a hostile engine writes to.
fn hostile() -> (AppSide, OwnedFd) {
    let (a, b) = pair().unwrap();
    (Line::new(a).unwrap(), b)
}

fn next<Out: Message, In: Message>(line: &Line<Out, In>) -> Result<(In, Vec<OwnedFd>), End> {
    line.next(&mut Vec::new())
}

fn picture(n: u64) -> ToApp {
    ToApp::Picture(Picture { page: 1, layer: Layer::Main, picture: n, width: 1, height: 1, pixels: Pixels::Memory { stride: 4 } })
}

fn file() -> OwnedFd {
    File::open("/dev/null").unwrap().into()
}

/// The descriptors that `raw` made and that are open still. Tests run side by side, so it counts one
/// device that nothing else here opens.
fn open_files() -> usize {
    std::fs::read_dir("/proc/self/fd").unwrap().filter(|f| std::fs::read_link(f.as_ref().unwrap().path()).is_ok_and(|to| to.ends_with("full"))).count()
}

/// Sends bytes and descriptors as they are, past everything that `Line` checks.
fn raw(socket: &OwnedFd, bytes: &[u8], files: usize) {
    let numbers: Vec<RawFd> = (0..files).map(|_| File::open("/dev/full").unwrap().into_raw_fd()).collect();
    let mut part = libc::iovec { iov_base: bytes.as_ptr().cast_mut().cast(), iov_len: bytes.len() };
    let mut control = [0u64; 32];
    // SAFETY: as in `Line::put`; `control` holds 32 descriptors and their header.
    unsafe {
        let mut head: libc::msghdr = std::mem::zeroed();
        head.msg_iov = &raw mut part;
        head.msg_iovlen = 1;
        if files > 0 {
            let size = size_of_val(&numbers[..]);
            head.msg_control = control.as_mut_ptr().cast();
            head.msg_controllen = libc::CMSG_SPACE(size as libc::c_uint) as _;
            let first = libc::CMSG_FIRSTHDR(&raw const head);
            (*first).cmsg_level = libc::SOL_SOCKET;
            (*first).cmsg_type = libc::SCM_RIGHTS;
            (*first).cmsg_len = libc::CMSG_LEN(size as libc::c_uint) as _;
            std::ptr::copy_nonoverlapping(numbers.as_ptr().cast::<u8>(), libc::CMSG_DATA(first), size);
        }
        assert!(libc::sendmsg(socket.as_raw_fd(), &raw const head, 0) >= 0, "{}", io::Error::last_os_error());
        numbers.iter().for_each(|n| drop(OwnedFd::from_raw_fd(*n)));
    }
}

#[test]
fn messages_arrive_whole_in_order_with_their_files() {
    let (app, engine) = joined();
    app.send(ToEngine::Close { page: 1 }, vec![]).unwrap();
    app.send(ToEngine::Do { page: 1, what: Command::Stop }, vec![]).unwrap();
    assert!(next(&engine).is_ok_and(|(m, f)| m == ToEngine::Close { page: 1 } && f.is_empty()));
    assert!(next(&engine).is_ok_and(|(m, _)| m == ToEngine::Do { page: 1, what: Command::Stop }));
    engine.send(picture(1), vec![file()]).unwrap();
    let (m, files) = next(&app).unwrap();
    assert!(m == picture(1) && files.len() == 1);
    // SAFETY: a question about an open descriptor.
    assert_ne!(unsafe { libc::fcntl(files[0].as_raw_fd(), libc::F_GETFD) } & libc::FD_CLOEXEC, 0, "no program we start gets it");
    assert!(engine.send(picture(2), vec![]).is_err(), "a picture without its file is not sent");
    assert!(app.send(ToEngine::Go { page: 1, address: "x".repeat(40_000) }, vec![]).is_err());
    app.send(ToEngine::Close { page: 3 }, vec![]).unwrap();
    assert!(next(&engine).is_ok_and(|(m, _)| m == ToEngine::Close { page: 3 }), "one that is refused does not end the line");
}

#[test]
fn the_end_comes_after_what_was_said() {
    let (app, engine) = joined();
    engine.send(ToApp::Closed { page: 1 }, vec![]).unwrap();
    drop(engine);
    assert!(next(&app).is_ok());
    assert_eq!(next(&app).err(), Some(End::Closed));
    assert_eq!(app.send(ToEngine::End, vec![]), Err(End::Closed));
    // From another thread, while this side waits.
    let (app, _engine) = joined();
    let app = Arc::new(app);
    let waits = std::thread::spawn({
        let app = app.clone();
        move || next(&app).err()
    });
    std::thread::sleep(Duration::from_millis(20));
    app.end(End::Broken("a test"));
    assert_eq!(waits.join().unwrap(), Some(End::Broken("a test")));
    // It ends between a message's arrival and its being heard.
    let (app, engine) = joined();
    let app = Arc::new(app);
    let waits = std::thread::spawn({
        let app = app.clone();
        move || next(&app).err()
    });
    std::thread::sleep(Duration::from_millis(20));
    let mut out = app.outbox();
    engine.send(ToApp::Closed { page: 1 }, vec![]).unwrap();
    std::thread::sleep(Duration::from_millis(20));
    app.close(&mut out, End::Broken("a test"));
    drop(out);
    assert_eq!(waits.join().unwrap(), Some(End::Broken("a test")), "nothing is heard after the end");
}

#[test]
fn a_side_that_does_not_read_holds_nobody_up() {
    let (app, engine) = joined();
    let app = Arc::new(app);
    // The app's reading thread is waiting already when the first message finds no room, and is the one
    // that sends it on.
    let sends = std::thread::spawn({
        let app = app.clone();
        move || next(&app).err()
    });
    let mods = Mods::default();
    let point = |x: f32| ToEngine::Input { page: 1, input: Input::PointerMove { x, y: 0.0, mods } };
    // Moves without end: the last one that waits is replaced, so they never fill the list.
    for n in 0..100_000 {
        app.send(point(n as f32), vec![]).unwrap();
    }
    assert_eq!(app.outbox().waiting.len(), 1);
    app.send(ToEngine::Close { page: 1 }, vec![]).unwrap();
    // Read again, everything arrives in its order, the newest move and then the close.
    let (mut last, mut buffer) = (-1.0, Vec::new());
    loop {
        match engine.next(&mut buffer).unwrap().0 {
            ToEngine::Input { input: Input::PointerMove { x, .. }, .. } => {
                assert!(x > last);
                last = x;
            }
            m => break assert!(m == ToEngine::Close { page: 1 }),
        }
    }
    assert_eq!(last, 99_999.0);
    drop(engine);
    assert_eq!(sends.join().unwrap(), Some(End::Closed));
}

#[test]
fn the_message_after_the_most_that_wait_ends_the_line() {
    let (app, _engine) = joined();
    let close = |page: u32| app.send(ToEngine::Close { page }, vec![]);
    let mut sent = 0;
    while app.outbox().waiting.is_empty() {
        close(sent).unwrap();
        sent += 1;
    }
    for n in 1..WAITING {
        close(n as u32).unwrap();
    }
    assert_eq!(app.outbox().waiting.len(), WAITING);
    assert_eq!(close(0), Err(End::Broken("too many messages wait")));
    assert_eq!(close(0), Err(End::Broken("too many messages wait")), "and it stays ended");
    assert_eq!(next(&app).err(), Some(End::Broken("too many messages wait")));
}

#[test]
fn what_waits_has_an_end_in_bytes_too() {
    let (app, _engine) = joined();
    let script = || ToEngine::Script { page: 1, script: "x".repeat(ADDRESS) };
    let length = message::write(&script(), 0).unwrap().len();
    while app.outbox().waiting.is_empty() {
        app.send(script(), vec![]).unwrap();
    }
    for _ in 1..WAITING_BYTES / length {
        app.send(script(), vec![]).unwrap();
    }
    assert_eq!(app.send(script(), vec![]), Err(End::Broken("too many messages wait")));
}

/// An app that is slow for a moment must not lose its engine because it has many pages.
#[test]
fn an_engine_has_room_for_how_all_its_pages_are() {
    let (_app, engine) = joined();
    let pages = 1..=PAGES as u32;
    for page in pages.clone() {
        for step in 0..3 {
            let address = Some("x".repeat(ADDRESS));
            engine.send(ToApp::State { page, life: Life::Live, address, title: "x".repeat(WORDS), loading: step < 2, can_back: false, can_forward: false }, vec![]).unwrap();
            engine.send(ToApp::Cursor { page, cursor: Cursor::Text }, vec![]).unwrap();
            engine.send(ToApp::Caret { page, place: None }, vec![]).unwrap();
        }
        (0..10).for_each(|_| engine.send(ToApp::Visit { page, address: String::new() }, vec![]).unwrap());
    }
    let out = engine.outbox();
    let newest = |page: u32| out.waiting.iter().filter(|(m, ..)| matches!(m, ToApp::State { page: p, loading: false, .. } if *p == page)).count();
    assert!(pages.skip(20).all(|page| newest(page) == 1), "each page's newest state, once");
}

#[test]
fn a_size_takes_the_older_ones_place() {
    let app = AppSide::held(pair().unwrap().0).unwrap();
    let size = |width: f32| ToEngine::Resize { page: 1, size: SurfaceSize { width, height: 1.0, scale: 1.0 } };
    let stop = ToEngine::Do { page: 1, what: Command::Stop };
    for m in [ToEngine::Close { page: 3 }, size(1.0), stop.clone(), size(2.0)] {
        app.send(m, vec![]).unwrap();
    }
    let waiting: Vec<ToEngine> = app.outbox().waiting.iter().map(|(m, ..)| m.clone()).collect();
    assert_eq!(waiting, [ToEngine::Close { page: 3 }, size(2.0), stop]);
}

#[test]
fn one_that_took_in_another_is_as_long_as_it_is_now() {
    let app = AppSide::held(pair().unwrap().0).unwrap();
    for x in [1.0, 123_456.79] {
        app.send(ToEngine::Input { page: 1, input: Input::PointerMove { x, y: 0.0, mods: Mods::default() } }, vec![]).unwrap();
    }
    let out = app.outbox();
    let [(message, _, length)] = &out.waiting.iter().collect::<Vec<_>>()[..] else { panic!("they are one") };
    assert_eq!(*length, message::write(message, 0).unwrap().len());
}

/// All programs of a person's may have only so many files under way together, and then the system refuses
/// one more though the other side has room. That passes when somebody reads, and must not end the engine.
#[test]
fn what_the_system_refuses_goes_later() {
    alone("line::channel::tests::a_person_with_room_for_few_files");
}

/// In a process of its own, as it gives up its rights and most of its room for files.
#[test]
#[ignore = "started by what_the_system_refuses_goes_later"]
fn a_person_with_room_for_few_files() {
    // Each picture has the most files that one may have. They are open before there is little room.
    let picture = |n: u64| {
        let pixels = Pixels::Card { fourcc: 0x3432_5241, modifier: 1, planes: vec![Plane { offset: 0, stride: 4 }; HANDLES] };
        ToApp::Picture(Picture { page: 1, layer: Layer::Main, picture: n, width: 1, height: 1, pixels })
    };
    let files = |_| (0..HANDLES).map(|_| file()).collect::<Vec<_>>();
    let (sent, lost): (Vec<_>, Vec<_>) = ((0..10).map(files).collect(), (0..10).map(files).collect());
    let ((app, engine), (_silent, other)) = (joined(), joined());
    // SAFETY: changes of this process alone, in a value that lives through both calls.
    unsafe {
        // An administrator has no such limit.
        if libc::geteuid() == 0 {
            assert_eq!(libc::setresuid(65_534, 65_534, 65_534), 0);
        }
        let mut limit: libc::rlimit = std::mem::zeroed();
        assert_eq!(libc::getrlimit(libc::RLIMIT_NOFILE, &raw mut limit), 0);
        limit.rlim_cur = 16;
        assert_eq!(libc::setrlimit(libc::RLIMIT_NOFILE, &raw const limit), 0);
    }
    // The thread that sends what waits, and the time that it takes of a processor.
    let sends = |engine: EngineSide| {
        std::thread::spawn(move || {
            let end = next(&engine).err();
            let mut took = libc::timespec { tv_sec: 0, tv_nsec: 0 };
            // SAFETY: room for the answer.
            unsafe { libc::clock_gettime(libc::CLOCK_THREAD_CPUTIME_ID, &raw mut took) };
            (end, Duration::new(took.tv_sec as u64, took.tv_nsec as u32))
        })
    };
    for (n, files) in sent.into_iter().enumerate() {
        engine.send(picture(n as u64), files).unwrap();
    }
    assert!(engine.outbox().waiting.len() >= 4, "it was to refuse some");
    let thread = sends(engine);
    std::thread::sleep(Duration::from_millis(200));
    for n in 0..10 {
        // Without room for the files, which are then closed: they are no more under way.
        let mut words = [0; 1024];
        // SAFETY: room for one message, as said.
        let got = unsafe { libc::recv(app.socket.as_raw_fd(), words.as_mut_ptr().cast(), words.len(), 0) };
        assert_eq!(message::read(&words[..usize::try_from(got).expect("a message")], HANDLES), Ok(picture(n)));
    }
    drop(app);
    assert_eq!(thread.join().unwrap().0, Some(End::Closed));
    // Nobody reads, so it does not pass.
    for (n, files) in lost.into_iter().enumerate() {
        other.send(picture(n as u64), files).unwrap();
    }
    let start = Instant::now();
    let (end, took) = sends(other).join().unwrap();
    assert_eq!(end, Some(End::Broken("the system does not send it")));
    assert!((GRACE..GRACE * 3).contains(&start.elapsed()), "after {:?}", start.elapsed());
    assert!(took < Duration::from_millis(500), "it waited, and was not busy with it: {took:?}");
}

#[test]
fn how_a_page_is_now_waits_once() {
    let (app, engine) = joined();
    let cursor = |n: u32| ToApp::Cursor { page: 1, cursor: if n.is_multiple_of(2) { Cursor::Text } else { Cursor::Pointer } };
    let caret = |n: u32| ToApp::Caret { page: 1, place: Some([n as f32, 0.0, 0.0, 1.0]) };
    let visit = || ToApp::Visit { page: 1, address: "between".into() };
    // Neither is the last that waits when the other comes.
    for n in 0..20_000 {
        engine.send(cursor(n), vec![]).unwrap();
        engine.send(caret(n), vec![]).unwrap();
    }
    engine.send(visit(), vec![]).unwrap();
    engine.send(cursor(20_000), vec![]).unwrap();
    let waiting: Vec<ToApp> = engine.outbox().waiting.iter().map(|(m, ..)| m.clone()).collect();
    assert_eq!(waiting, [caret(19_999), visit(), cursor(20_000)]);
    drop(app);
}

#[test]
fn a_hostile_message_ends_the_line_and_leaves_nothing_open() {
    let good = message::write(&picture(1), 1).unwrap();
    let before = open_files();
    let say = |bytes: &[u8], files: usize| {
        let (app, engine) = hostile();
        raw(&engine, bytes, files);
        next(&app).err()
    };
    assert_eq!(say(&good, 1), None, "the good one is taken");
    assert_eq!(say(&good, 0), Some(End::Broken("a number of descriptors that the message does not say")));
    assert_eq!(say(&good, 2), Some(End::Broken("a number of descriptors that the message does not say")));
    assert_eq!(say(&good, HANDLES + 1), Some(End::Broken("too many descriptors")));
    assert_eq!(say(&good, 30), Some(End::Broken("too many descriptors")));
    assert_eq!(say(&vec![b' '; MESSAGE_BYTES + 1], 0), Some(End::Broken("a message too long")));
    assert_eq!(say(&vec![b' '; MESSAGE_BYTES + 1], 4), Some(End::Broken("a message too long")));
    assert_eq!(say(b"\xff\xfe", 3), Some(End::Broken("not a message")));
    assert_eq!(say(b"", 0), Some(End::Closed), "an empty one is the end");
    // One that this side does not know is passed over, and what came with it is closed.
    let (app, engine) = hostile();
    raw(&engine, br#"{"is":"weather"}"#, 4);
    raw(&engine, br#"{"is":"closed","page":1}"#, 0);
    assert!(next(&app).is_ok_and(|(m, f)| m == ToApp::Closed { page: 1 } && f.is_empty()));
    drop((app, engine));
    let mut chance = Chance(0x2055);
    for _ in 0..3000 {
        let mut bytes = good.clone();
        let at = chance.below(bytes.len());
        bytes[at] = chance.next() as u8;
        say(&bytes[..chance.below(bytes.len()) + 1], chance.below(8));
    }
    assert_eq!(open_files(), before, "a descriptor was left open");
}
