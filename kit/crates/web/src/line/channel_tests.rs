use std::fs::File;
use std::io;
use std::os::fd::{AsRawFd, FromRawFd, OwnedFd, RawFd};
use std::sync::{Arc, mpsc};
use std::time::Duration;

use super::super::message::tests::{Chance, alone};
use super::super::message::{ADDRESS, Command, Life, ToApp, ToEngine, WORDS, cursor_parts};
use super::super::{HANDLES, MESSAGE_BYTES, PAGES, Picture, Pixels, Plane, WAITING, WAITING_BYTES, pair};
use super::super::socket::check;
use super::*;
use kit_core::surface::{Cursor, CursorPicture, Input, Layer, Mods, SurfaceSize};

type AppSide = Line<ToEngine, ToApp>;
type EngineSide = Line<ToApp, ToEngine>;

fn joined() -> (AppSide, EngineSide) {
    let (a, b) = pair().unwrap();
    (Line::new(Way::new(a).unwrap()), Line::new(Way::new(b).unwrap()))
}

/// The framework's end, and the bare socket that a hostile engine writes to.
fn hostile() -> (AppSide, OwnedFd) {
    let (a, b) = pair().unwrap();
    (Line::new(Way::new(a).unwrap()), b)
}

fn next<Out: Message, In: Message>(line: &Line<Out, In>) -> Result<(In, Vec<OwnedFd>), End> {
    line.next(&mut Vec::new())
}

fn picture(n: u64) -> ToApp {
    ToApp::Picture(Picture { page: 1, layer: Layer::Main, picture: n, width: 1, height: 1, pixels: Pixels::Memory { stride: 4 } })
}

/// Memory, as a picture may be in. Tests run side by side, so each kind of it has its name.
fn memory(name: &std::ffi::CStr) -> OwnedFd {
    // SAFETY: a new block of memory, taken over at once.
    unsafe { OwnedFd::from_raw_fd(check(libc::memfd_create(name.as_ptr(), libc::MFD_CLOEXEC)).unwrap()) }
}

fn file() -> OwnedFd {
    memory(c"picture")
}

/// How many files whose name has this in it are open.
fn open_files(name: &str) -> usize {
    std::fs::read_dir("/proc/self/fd").unwrap().filter(|f| std::fs::read_link(f.as_ref().unwrap().path()).is_ok_and(|to| to.to_string_lossy().contains(name))).count()
}

/// Sends bytes and descriptors as they are, past everything that `Line` checks.
fn raw(socket: &OwnedFd, bytes: &[u8], files: &[OwnedFd]) {
    let numbers: Vec<RawFd> = files.iter().map(AsRawFd::as_raw_fd).collect();
    let mut part = libc::iovec { iov_base: bytes.as_ptr().cast_mut().cast(), iov_len: bytes.len() };
    let mut control = [0u64; 32];
    // SAFETY: as in `Line::put`; `control` holds 32 descriptors and their header.
    unsafe {
        let mut head: libc::msghdr = std::mem::zeroed();
        head.msg_iov = &raw mut part;
        head.msg_iovlen = 1;
        if !files.is_empty() {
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
    // The first word of a line that was held comes before as many.
    let app = AppSide::held(Way::new(pair().unwrap().0).unwrap());
    for n in 0..WAITING {
        app.send(ToEngine::Close { page: n as u32 }, vec![]).unwrap();
    }
    app.begin(ToEngine::End);
    assert_eq!(app.send(ToEngine::Close { page: 0 }, vec![]), Err(End::Broken("too many messages wait")));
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
            engine.send(ToApp::State { page, life: Life::Live, address, title: "x".repeat(WORDS), loading: step < 2, can_back: false, can_forward: false, ended: None, shows_error: false }, vec![]).unwrap();
            engine.send(ToApp::Cursor { page, cursor: Cursor::Text }, vec![]).unwrap();
            engine.send(ToApp::Caret { page, place: None, is_secret: false }, vec![]).unwrap();
        }
        (0..10).for_each(|_| engine.send(ToApp::Visit { page, address: String::new() }, vec![]).unwrap());
    }
    let out = engine.outbox();
    let newest = |page: u32| out.waiting.iter().filter(|(m, ..)| matches!(m, ToApp::State { page: p, loading: false, .. } if *p == page)).count();
    assert!(pages.skip(20).all(|page| newest(page) == 1), "each page's newest state, once");
}

#[test]
fn a_size_takes_the_older_ones_place() {
    let app = AppSide::held(Way::new(pair().unwrap().0).unwrap());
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
    let app = AppSide::held(Way::new(pair().unwrap().0).unwrap());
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
        let got = unsafe { libc::recv(app.way.socket.as_raw_fd(), words.as_mut_ptr().cast(), words.len(), 0) };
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
    let caret = |n: u32| ToApp::Caret { page: 1, place: Some([n as f32, 0.0, 0.0, 1.0]), is_secret: false };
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
fn a_picture_of_the_pointer_waits_once_with_all_its_parts() {
    let (app, engine) = joined();
    let picture = |shade: u8| CursorPicture::new(256, 256, [0, 0], 2.0, vec![shade; 256 * 256 * 4]).unwrap();
    // More than the line holds for an app that reads nothing.
    for shade in 0..200 {
        cursor_parts(1, &picture(shade)).for_each(|part| engine.send(part, vec![]).unwrap());
    }
    // What went out before there was no room stays; of what waits, only the newest.
    let waiting: Vec<ToApp> = engine.outbox().waiting.iter().map(|(m, ..)| m.clone()).collect();
    assert!(!waiting.is_empty(), "the line has room for not one of them");
    assert!(waiting.len() <= 6 && waiting == cursor_parts(1, &picture(199)).skip(6 - waiting.len()).collect::<Vec<_>>());
    engine.send(ToApp::Cursor { page: 1, cursor: Cursor::Text }, vec![]).unwrap();
    let waiting: Vec<ToApp> = engine.outbox().waiting.iter().map(|(m, ..)| m.clone()).collect();
    assert_eq!(waiting, [ToApp::Cursor { page: 1, cursor: Cursor::Text }]);
    drop(app);
}

#[test]
fn a_hostile_message_ends_the_line_and_leaves_nothing_open() {
    let good = message::write(&picture(1), 1).unwrap();
    let kept = |count: usize| (0..count).map(|_| memory(c"hostile")).collect::<Vec<_>>();
    let say = |bytes: &[u8], files: usize| {
        let (app, engine) = hostile();
        raw(&engine, bytes, &kept(files));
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
    raw(&engine, br#"{"is":"weather"}"#, &kept(4));
    raw(&engine, br#"{"is":"closed","page":1}"#, &[]);
    assert!(next(&app).is_ok_and(|(m, f)| m == ToApp::Closed { page: 1 } && f.is_empty()));
    drop((app, engine));
    let mut chance = Chance(0x2055);
    for _ in 0..3000 {
        let mut bytes = good.clone();
        let at = chance.below(bytes.len());
        bytes[at] = chance.next() as u8;
        say(&bytes[..chance.below(bytes.len()) + 1], chance.below(8));
    }
    assert_eq!(open_files("hostile"), 0, "a descriptor was left open");
}

/// A descriptor may be anything, and only a picture's gets in.
#[test]
fn a_file_that_is_no_pictures_ends_the_line() {
    let good = message::write(&picture(1), 1).unwrap();
    // The end of a pipe that nobody writes to: reading it would wait forever.
    let mut ends = [0; 2];
    // SAFETY: room for two descriptors, both taken over at once.
    let [pipe, _other] = unsafe {
        assert_eq!(libc::pipe(ends.as_mut_ptr()), 0);
        ends.map(|n| OwnedFd::from_raw_fd(n))
    };
    for other in [File::open("/proc/self/exe").unwrap().into(), File::open("/dev/zero").unwrap().into(), pipe] {
        for files in [vec![other.try_clone().unwrap()], vec![file(), other]] {
            let (app, engine) = hostile();
            raw(&engine, &good, &files);
            assert_eq!(next(&app).err(), Some(End::Broken("a file that is no picture")));
        }
    }
    // Closed on a thread that nobody waits for.
    let (app, engine) = hostile();
    raw(&engine, &good, &[File::open("/dev/full").unwrap().into()]);
    assert!(next(&app).is_err());
    let start = Instant::now();
    while open_files("/dev/full") > 0 {
        assert!(start.elapsed() < Duration::from_secs(10), "a descriptor was left open");
        std::thread::yield_now();
    }
}

/// A connection that waits for its other side when it is closed, sent along and never taken.
#[test]
fn what_nobody_took_holds_nobody_up() {
    let far = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
    let mut near = std::net::TcpStream::connect(far.local_addr().unwrap()).unwrap();
    near.set_nonblocking(true).unwrap();
    while io::Write::write(&mut near, &[0; 1 << 16]).is_ok() {}
    let waits = libc::linger { l_onoff: 1, l_linger: 10 };
    // SAFETY: reads `waits`, which is as long as said.
    check(unsafe { libc::setsockopt(near.as_raw_fd(), libc::SOL_SOCKET, libc::SO_LINGER, (&raw const waits).cast(), size_of_val(&waits) as _) }).unwrap();
    let (app, engine) = hostile();
    raw(&engine, b"{}", &[near.into()]);
    let start = Instant::now();
    drop(app);
    assert!(start.elapsed() < Duration::from_secs(5), "{:?}", start.elapsed());
}

#[test]
fn a_file_that_nobody_answers_for_holds_nobody_up() {
    alone("line::channel::tests::an_engine_with_a_file_system");
    alone("line::channel::tests::an_engine_with_a_file_system_in_an_epoll");
}

/// From now on this thread, and those that it starts, wait without an end in each call about the file
/// `number` that the kernel hands to its file system. So does one in a program (FUSE) that never answers; to
/// have a real one takes rights that CI has not. It lasts until what this gives back is closed.
fn unanswered(number: RawFd) -> OwnedFd {
    let calls = [libc::SYS_fstat, libc::SYS_newfstatat, libc::SYS_statx, libc::SYS_fstatfs, libc::SYS_lseek, libc::SYS_read, libc::SYS_pread64, libc::SYS_close];
    let line = |code: u16, k: u32, jt: usize, jf: u8| libc::sock_filter { code, jt: jt as u8, jf, k };
    // Of linux/bpf_common.h and linux/seccomp.h: load a word, go on if it is the same, answer.
    let (load, same, answer) = (|at: u32| line(0x20, at, 0, 0), |k: u32, jt: usize, jf: u8| line(0x15, k, jt, jf), |k: u32| line(0x06, k, 0, 0));
    let (allowed, asked) = (answer(0x7fff_0000), answer(0x7fc0_0000));
    // The call's number is at 0, and the half of its first argument that holds a descriptor at 16.
    let mut filter = vec![load(0)];
    filter.extend(calls.iter().enumerate().map(|(n, call)| same(*call as u32, calls.len() - n, 0)));
    filter.extend([allowed, load(16), same(number as u32, 0, 1), asked, allowed]);
    let program = libc::sock_fprog { len: filter.len() as u16, filter: filter.as_mut_ptr() };
    // SAFETY: a rule for this thread, read out of `filter` within the call; the descriptor is new.
    unsafe {
        assert_eq!(libc::prctl(libc::PR_SET_NO_NEW_PRIVS, 1, 0, 0, 0), 0);
        let made = libc::syscall(libc::SYS_seccomp, 1, 8, &raw const program);
        OwnedFd::from_raw_fd(check(made as libc::c_int).unwrap())
    }
}

/// In a process of its own, where nothing else opens a file: so it is known which number one gets.
#[test]
#[ignore = "started by a_file_that_nobody_answers_for_holds_nobody_up"]
fn an_engine_with_a_file_system() {
    let number = sent_with_nobody_there(File::open("/dev/null").unwrap().into(), 0);
    let is_there = std::fs::read_link(format!("/proc/self/fd/{number}")).is_ok_and(|to| to.ends_with("null"));
    assert!(is_there, "another file than the one that this is about");
}

/// What the kernel says of an epoll waits for whoever asks the files in it how they are, and that may be waiting
/// for such a file system. So it is the reading of it that never ends here.
#[test]
#[ignore = "started by a_file_that_nobody_answers_for_holds_nobody_up"]
fn an_engine_with_a_file_system_in_an_epoll() {
    // SAFETY: a new descriptor, taken over at once.
    let epoll = unsafe { OwnedFd::from_raw_fd(check(libc::epoll_create1(libc::EPOLL_CLOEXEC)).unwrap()) };
    sent_with_nobody_there(epoll, 1);
}

/// Sends the file to an app that waits for good when it asks for the number that this file gets there (`which` is
/// 0), or that the next one gets which the app opens (1). Gives back the first of the two.
fn sent_with_nobody_there(file: OwnedFd, which: usize) -> RawFd {
    let (app, engine) = hostile();
    raw(&engine, &message::write(&picture(1), 1).unwrap(), &[file]);
    // A file gets the lowest number that is free. These three are held until then, the last for the rule itself.
    let places = [(); 3].map(|()| File::open("/dev/zero").unwrap());
    let numbers = places.each_ref().map(|f| f.as_raw_fd());
    let [first, second, last] = places;
    let ((tell, told), (go, goes)) = (mpsc::channel(), mpsc::channel::<()>());
    std::thread::spawn(move || {
        drop(last);
        let _asked = unanswered(numbers[which]);
        tell.send(None).unwrap();
        goes.recv().unwrap();
        tell.send(next(&app).err()).unwrap();
        goes.recv().ok();
    });
    assert_eq!(told.recv(), Ok(None));
    drop((first, second));
    go.send(()).unwrap();
    assert_eq!(told.recv_timeout(Duration::from_secs(10)), Ok(Some(End::Broken("a file that is no picture"))));
    numbers[0]
}
