use std::ffi::c_void;
use std::os::fd::AsRawFd;
use std::process::Command;
use std::time::{Duration, Instant};

use super::super::Line;
use super::super::message::{ToApp, ToEngine};
use super::*;

/// Longer than anything here takes.
const LONG: Duration = Duration::from_secs(30);
/// Sooner than what is slow to close is closed.
pub(in super::super) const SOON: Duration = Duration::from_secs(5);
const RIGHT_SEND: u32 = 0;

unsafe extern "C" {
    fn mach_port_get_refs(task: Name, name: Name, right: u32, refs: *mut u32) -> Code;
    fn IOSurfaceIsInUse(surface: *mut c_void) -> bool;
    fn IOSurfaceGetID(surface: *mut c_void) -> u32;
}

pub(in super::super) fn is_in_use(surface: &Surface) -> bool {
    // SAFETY: a live surface.
    unsafe { IOSurfaceIsInUse(surface.as_ptr()) }
}

pub(in super::super) fn is_same(one: &Surface, other: &Surface) -> bool {
    // SAFETY: two live surfaces.
    unsafe { IOSurfaceGetID(one.as_ptr()) == IOSurfaceGetID(other.as_ptr()) }
}

/// Both sides in this process, met. The kernel names this process as the sender, so it is the one let in.
pub(in super::super) fn joined() -> (Way, Way) {
    let app = Way::new().unwrap();
    let answer = knocks(&app);
    assert_eq!(app.put(b"early", &[]), Ok(Put::Full), "nobody to send to yet");
    meets(&app);
    let engine = Way::enter(&answer).unwrap();
    (app, engine)
}

/// This process greets, as the program that was started. The answer comes to the port.
fn knocks(app: &Way) -> Port {
    let mut answer = None;
    app.start(|| {
        answer = Some(Way::knock()?);
        Ok(std::process::id() as libc::pid_t)
    })
    .unwrap();
    answer.unwrap()
}

/// Receives until the other side is let in.
fn meets(app: &Way) {
    while lock(&app.theirs).port.is_none() {
        assert!(nothing(app));
    }
}

fn nothing(side: &Way) -> bool {
    side.receive(&mut Vec::new(), Put::Sent).unwrap().is_none()
}

/// The next message, past what only the kernel and this side's own threads say.
pub(in super::super) fn next(side: &Way) -> Result<(Vec<u8>, Vec<Surface>), End> {
    let mut buffer = Vec::new();
    loop {
        if let Some((_, surfaces)) = side.receive(&mut buffer, Put::Sent)? {
            return Ok((buffer, surfaces));
        }
    }
}

/// How many holds to send there are on a port of this process. Rights to one port share one name, so
/// what a message left behind shows here.
fn holds(port: &Port) -> u32 {
    let mut refs = 0;
    // SAFETY: a name of ours, and room for the answer.
    ok(unsafe { mach_port_get_refs(me(), port.0, RIGHT_SEND, &raw mut refs) }).unwrap();
    refs
}

/// Waits until there are only so many: what came is given back on a thread of its own.
fn only(port: &Port, most: u32) {
    let since = Instant::now();
    while holds(port) > most {
        assert!(since.elapsed() < LONG, "what came with it is given back");
        std::thread::yield_now();
    }
    assert_eq!(holds(port), most);
}

fn text(rights: usize) -> Vec<u8> {
    format!("with {rights}").into_bytes()
}

#[test]
fn messages_arrive_whole_in_order_with_their_surfaces() {
    let (app, engine) = joined();
    let drawn: Vec<_> = (1..=HANDLES as u32).map(|n| Surface::new(n, 1).unwrap()).collect();
    for n in 0..=HANDLES {
        let rights: Vec<_> = drawn[..n].iter().map(|s| s.right().unwrap()).collect();
        assert_eq!(engine.put(&text(n), &rights), Ok(Put::Sent));
    }
    assert_eq!(app.put(&vec![7; MESSAGE_BYTES], &[]), Ok(Put::Sent));
    for n in 0..=HANDLES {
        let (bytes, surfaces) = next(&app).unwrap();
        assert!(bytes == text(n) && surfaces.len() == n && surfaces.iter().zip(1..).all(|(s, width)| s.is(width, 1)));
    }
    assert_eq!(next(&engine).unwrap().0.len(), MESSAGE_BYTES);
}

#[test]
fn the_end_comes_after_what_was_said() {
    let (app, engine) = joined();
    engine.put(b"last", &[]).unwrap();
    drop(engine);
    assert_eq!(next(&app).unwrap().0, b"last");
    assert_eq!(next(&app).err(), Some(End::Closed));
    assert_eq!(app.put(b"to nobody", &[]), Err(End::Closed));
    // One that only stops sending.
    let (app, engine) = joined();
    app.put(b"last", &[]).unwrap();
    app.shut();
    assert_eq!(next(&engine).unwrap().0, b"last");
    assert_eq!(next(&engine).err(), Some(End::Closed));
    // Before the two have met.
    let app = Way::new().unwrap();
    let answer = knocks(&app);
    app.shut();
    assert!(Way::enter(&answer).is_err(), "the greeting goes with the door");
    assert!(app.start(|| Ok(std::process::id() as libc::pid_t)).is_err(), "and there is no other");
    // Between the answer and the first word.
    let app = Way::new().unwrap();
    let answer = knocks(&app);
    meets(&app);
    app.shut();
    assert_eq!(next(&Way::enter(&answer).unwrap()).err(), Some(End::Closed));
}

#[test]
fn a_side_that_does_not_read_holds_nobody_up() {
    let (app, engine) = joined();
    let drawn = Surface::new(8, 8).unwrap();
    for round in 0..3 {
        let mut went = 0;
        while engine.put(b"x", &[]) == Ok(Put::Sent) {
            went += 1;
        }
        assert!((1..=QUEUE).contains(&went), "round {round}: {went}");
        assert_eq!(engine.put(b"x", &[drawn.right().unwrap()]), Ok(Put::Full), "still none");
        assert!(!is_in_use(&drawn), "one that found no room leaves nothing behind");
        for _ in 0..went {
            next(&app).unwrap();
        }
        // The kernel says that there is room, and nothing else came.
        assert!(nothing(&engine));
    }
    assert_eq!(engine.put(b"y", &[]), Ok(Put::Sent));
    engine.wake();
    assert!(nothing(&engine));
}

/// Sends to the app past everything that `put` checks.
fn raw(engine: &Way, change: impl FnOnce(&mut Vec<u64>, &mut u32), rights: &[(Name, u8)], what: i32) {
    let to = lock(&engine.theirs).port.as_ref().unwrap().name();
    let mut room = Vec::new();
    let mut size = write(&mut room, what, (to, COPY_SEND), rights, b"{}");
    change(&mut room, &mut size);
    room.resize((size as usize).div_ceil(8).max(room.len()), 0);
    send(&mut room, size, 0, 0).unwrap();
}

/// Makes it longer than there is room for.
fn lengthen(room: &mut Vec<u64>, size: &mut u32) {
    *size = ROOM as u32;
    room.resize(ROOM.div_ceil(8), 0);
    put_word(room, 4, ROOM as u32);
}

fn put_word(room: &mut [u64], at: usize, word: u32) {
    // SAFETY: a place in the message.
    unsafe { room.as_mut_ptr().cast::<u32>().add(at / 4).write(word) };
}

#[test]
fn what_no_message_of_ours_has_ends_the_line() {
    let port = Port::new().unwrap();
    let own = port.right().unwrap();
    let copy = (own.name(), COPY_SEND);
    let refused = |rule: &str, change: &dyn Fn(&mut Vec<u64>, &mut u32), rights: &[(Name, u8)], what: i32| {
        let (app, engine) = joined();
        raw(&engine, |room, size| change(room, size), rights, what);
        assert_eq!(next(&app).err(), Some(End::Broken(match rule {
            "short" => "a message too short",
            "rights" => "rights that a message does not have",
            "kind" => "a right of another kind",
            "length" => "a text of another length",
            "long" => "a message too long",
            "surface" => "a picture that is no surface",
            _ => "a message out of its turn",
        })), "{rule}");
        drop(app);
        only(&port, 1);
    };
    let same = |_: &mut Vec<u64>, _: &mut u32| {};
    refused("rights", &same, &[copy; HANDLES + 1], MESSAGE);
    refused("rights", &|room, _| put_word(room, HEADER, 1), &[], MESSAGE);
    // It asks for an answer.
    refused("rights", &|room, _| {
        put_word(room, 0, u32::from(COPY_SEND) | u32::from(COPY_SEND) << 8);
        put_word(room, 12, own.name());
    }, &[], MESSAGE);
    refused("kind", &same, &[copy, (0, COPY_SEND)], MESSAGE);
    // A port to receive from: it would be ours to look after.
    let mut given = 0;
    // SAFETY: a new name into a variable of ours; the message takes it along.
    ok(unsafe { mach_port_allocate(me(), RIGHT_RECEIVE, &raw mut given) }).unwrap();
    refused("kind", &same, &[copy, (given, MOVE_RECEIVE)], MESSAGE);
    let is_there = || {
        let mut refs = 0;
        // SAFETY: a name, and room for the answer.
        unsafe { mach_port_get_refs(me(), given, RIGHT_RECEIVE, &raw mut refs) == 0 }
    };
    let since = Instant::now();
    while is_there() {
        assert!(since.elapsed() < LONG, "it is given back too");
        std::thread::yield_now();
    }
    refused("surface", &same, &[copy], MESSAGE);
    refused("length", &|room, _| put_word(room, RIGHTS, 3000), &[], MESSAGE);
    refused("length", &|room, _| put_word(room, RIGHTS, u32::MAX), &[], MESSAGE);
    refused("short", &|room, size| {
        *size = HEADER as u32;
        put_word(room, 4, HEADER as u32);
    }, &[], MESSAGE);
    refused("long", &lengthen, &[copy], MESSAGE);
    // The kernel's words, from somebody else; and what belongs to the start.
    for what in [NO_SENDERS, SEND_POSSIBLE, DEAD_NAME, GREETING, WELCOME, 77] {
        refused("turn", &same, &[copy], what);
    }
}

#[test]
fn memory_and_lists_in_a_message_are_refused() {
    let port = Port::new().unwrap();
    let own = port.right().unwrap();
    let (page, list) = (vec![1u8; 4096], [own.name(); 2]);
    // What a descriptor says of itself: its kind in the last byte, how a right is given before that.
    let memory = (page.as_ptr() as usize, 1 << 24, 4096);
    let rights = (list.as_ptr() as usize, 2 << 24 | u32::from(COPY_SEND) << 16, 2);
    for (at, about, length) in [memory, rights] {
        let (app, engine) = joined();
        raw(&engine, |room, size| {
            let mut m = Vec::new();
            // Room for one of them, which is a little longer than a right's.
            *size = write(&mut m, MESSAGE, (lock(&engine.theirs).port.as_ref().unwrap().name(), COPY_SEND), &[(0, 0), (0, 0)], b"");
            put_word(&mut m, HEADER, 1);
            // SAFETY: a place in the message, for an address.
            unsafe { m.as_mut_ptr().cast::<u8>().add(RIGHTS).cast::<usize>().write_unaligned(at) };
            put_word(&mut m, RIGHTS + 8, about);
            put_word(&mut m, RIGHTS + 12, length);
            *room = m;
        }, &[], MESSAGE);
        assert_eq!(next(&app).err(), Some(End::Broken("a right of another kind")));
        only(&port, 1);
    }
}

/// Sends to the door that this process was given, past everything that `knock` does.
fn at_the_door(door: &Right, what: i32, rights: &[(Name, u8)], length: usize) -> io::Result<()> {
    let mut room = Vec::new();
    let size = write(&mut room, what, (door.name(), COPY_SEND), rights, &vec![b' '; length]);
    send(&mut room, size, 0, 0)
}

#[test]
fn a_stranger_is_not_let_in() {
    let app = Way::new().unwrap();
    let mut program = None;
    let mut strangers = Vec::new();
    let (_far, slow) = slow_to_close();
    // This process greets, and fills the door, while the program that was started is another.
    app.start(|| {
        let door = registered()?.remove(0);
        at_the_door(&door, 77, &[(slow.name(), COPY_SEND)], 2)?;
        at_the_door(&door, 77, &[], ROOM)?;
        for _ in 0..QUEUE - 3 {
            at_the_door(&door, 77, &[], 2)?;
        }
        strangers.push(Way::knock()?);
        let child = Command::new("/bin/sleep").arg("60").spawn()?;
        let pid = child.id() as libc::pid_t;
        program = Some(child);
        Ok(pid)
    })
    .unwrap();
    drop(slow);
    let start = Instant::now();
    for _ in 0..QUEUE {
        assert!(nothing(&app));
        assert_eq!(app.put(b"secret", &[]), Ok(Put::Full));
    }
    assert!(start.elapsed() < SOON, "{:?}", start.elapsed());
    assert!(Way::enter(&strangers[0]).is_err(), "its greeting was thrown away");
    let mut program = program.unwrap();
    program.kill().unwrap();
    program.wait().unwrap();
    // It may have found no room, so another one is started, on the same line.
    std::thread::scope(|s| {
        s.spawn(|| {
            while lock(&app.door).door.as_ref().is_some_and(|d| !d.is_given_up) {
                assert!(nothing(&app));
            }
        });
        assert!(app.was_crowded_out(Instant::now() + LONG));
    });
    let answer = std::thread::scope(|s| {
        // Somebody waits here while it starts, as in an app.
        s.spawn(|| meets(&app));
        let answer = knocks(&app);
        assert!(!app.was_crowded_out(Instant::now() + LONG));
        answer
    });
    let engine = Way::enter(&answer).unwrap();
    assert_eq!(app.put(b"hello", &[]), Ok(Put::Sent));
    assert_eq!(next(&engine).unwrap().0, b"hello");
}

#[test]
fn a_greeting_brings_one_right_to_one_answer() {
    let port = Port::new().unwrap();
    let own = port.right().unwrap();
    let (once, any) = ((port.0, MAKE_SEND_ONCE), (own.name(), COPY_SEND));
    for (what, rights) in [(GREETING, &[any][..]), (GREETING, &[]), (GREETING, &[once, once]), (WELCOME, &[once]), (MESSAGE, &[])] {
        let app = Way::new().unwrap();
        app.start(|| at_the_door(&registered()?.remove(0), what, rights, 0).map(|()| std::process::id() as libc::pid_t)).unwrap();
        assert!(matches!(app.receive(&mut Vec::new(), Put::Sent), Err(End::Broken(_))), "{what} with {}", rights.len());
        only(&port, 1);
    }
}

#[test]
fn what_waits_at_the_door_holds_nobody_up() {
    let mut fars = Vec::new();
    let mut knocks_with_more = |app: &Way, pid: libc::pid_t| {
        let (far, slow) = slow_to_close();
        fars.push(far);
        let mut answer = None;
        let started = app.start(|| {
            // It takes the door away from what this program starts.
            let door = registered()?.remove(0);
            answer = Some(Way::knock()?);
            at_the_door(&door, 77, &[(slow.name(), COPY_SEND)], 2)?;
            Ok(pid)
        });
        (started, answer)
    };
    let me = std::process::id() as libc::pid_t;
    let start = Instant::now();
    let app = Way::new().unwrap();
    let (started, _answer) = knocks_with_more(&app, me);
    started.unwrap();
    meets(&app);
    let app = Way::new().unwrap();
    knocks_with_more(&app, me).0.unwrap();
    app.shut();
    // A program that ended at once: no process has that number.
    assert!(knocks_with_more(&Way::new().unwrap(), libc::pid_t::MAX).0.is_err());
    assert!(start.elapsed() < SOON, "{:?}", start.elapsed());
}

#[test]
fn a_program_that_ends_outside_is_the_end() {
    for (strangers, waits) in [(false, true), (true, false)] {
        let app = Way::new().unwrap();
        let mut program = None;
        app.start(|| {
            if strangers {
                Way::knock()?;
            }
            let child = Command::new("/bin/sleep").arg("60").spawn()?;
            let pid = child.id() as libc::pid_t;
            program = Some(child);
            Ok(pid)
        })
        .unwrap();
        if strangers {
            assert!(nothing(&app));
        }
        if !waits {
            assert!(!app.was_crowded_out(Instant::now()), "it lives, and nobody asks again");
        }
        let mut program = program.unwrap();
        program.kill().unwrap();
        program.wait().unwrap();
        assert_eq!(next(&app).err(), Some(End::Closed));
    }
}

/// Not a test of its own: the program that the next one starts, which is this one again.
#[test]
#[ignore = "started by a_program_is_let_in_and_its_end_is_seen"]
fn the_other_side() {
    let Ok(role) = std::env::var("KIT_PORTS_TEST") else { return };
    let answer = Way::knock().unwrap();
    assert!(registered().unwrap().is_empty(), "what this program starts gets nothing");
    if role == "leaves" {
        drop(answer);
        // SAFETY: stops this process, which has no other test.
        unsafe { libc::raise(libc::SIGSTOP) };
        return;
    }
    let engine = Way::enter(&answer).unwrap();
    if role == "greets" {
        return;
    }
    let (bytes, surfaces) = next(&engine).unwrap();
    let rights: Vec<_> = surfaces.iter().map(|s| s.right().unwrap()).collect();
    engine.put(&bytes, &rights).unwrap();
    // Until it is killed, or the app is gone.
    assert_eq!(next(&engine).err(), Some(End::Closed));
}

#[test]
fn a_program_is_let_in_and_its_end_is_seen() {
    for role in ["greets", "leaves", "answers", "is killed"] {
        let app = Way::new().unwrap();
        let mut program = None;
        app.start(|| {
            let mut c = Command::new(std::env::current_exe()?);
            c.args(["--ignored", "--exact", "line::ports::tests::the_other_side"]).env("KIT_PORTS_TEST", role).stdout(std::process::Stdio::null());
            let child = c.spawn()?;
            let pid = child.id() as libc::pid_t;
            program = Some(child);
            Ok(pid)
        })
        .unwrap();
        let mut program = program.unwrap();
        {
            let _alone = lock(&STARTS);
            assert!(registered().unwrap().is_empty(), "the door is registered for the start only");
        }
        if role == "leaves" {
            // Its greeting is at the door by then, with a port that is gone, and the program is there.
            let pid = program.id() as libc::pid_t;
            // SAFETY: a child of this process, whose word goes nowhere.
            assert_eq!(unsafe { libc::waitpid(pid, std::ptr::null_mut(), libc::WUNTRACED) }, pid);
        } else if role != "greets" {
            meets(&app);
            let drawn = Surface::new(8, 8).unwrap();
            app.put(b"there and back", &[drawn.right().unwrap()]).unwrap();
            let (bytes, surfaces) = next(&app).unwrap();
            assert!(bytes == b"there and back" && surfaces.len() == 1 && is_same(&surfaces[0], &drawn), "{role}");
        }
        let since = Instant::now();
        match role {
            "answers" => app.shut(),
            "is killed" => program.kill().unwrap(),
            _ => {}
        }
        if role != "answers" {
            assert_eq!(next(&app).err(), Some(End::Closed), "{role}");
        }
        if role == "leaves" {
            program.kill().unwrap();
        }
        assert_eq!(program.wait().unwrap().success(), ["greets", "answers"].contains(&role), "{role}");
        assert!(since.elapsed() < Duration::from_secs(5), "{role}: told by the kernel, not by a clock");
    }
}

unsafe extern "C" {
    fn fileport_makeport(file: libc::c_int, port: *mut Name) -> libc::c_int;
}

/// A connection that waits for its other side when it is closed, as a right that a message can take along,
/// and that other side.
pub(in super::super) fn slow_to_close() -> (impl Sized, Right) {
    let far = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
    let mut near = std::net::TcpStream::connect(far.local_addr().unwrap()).unwrap();
    near.set_nonblocking(true).unwrap();
    while io::Write::write(&mut near, &[0; 1 << 16]).is_ok() {}
    near.set_nonblocking(false).unwrap();
    let waits = libc::linger { l_onoff: 1, l_linger: 10 };
    let mut port = 0;
    // SAFETY: reads `waits`, which is as long as said, and writes a new right into a variable of ours.
    unsafe {
        let set = libc::setsockopt(near.as_raw_fd(), libc::SOL_SOCKET, libc::SO_LINGER_SEC, (&raw const waits).cast(), size_of_val(&waits) as _);
        assert_eq!((set, fileport_makeport(near.as_raw_fd(), &raw mut port)), (0, 0));
    }
    (far, Right::new(port).unwrap())
}

#[test]
fn what_nobody_took_holds_nobody_up() {
    let (_far, slow) = slow_to_close();
    let (app, engine) = joined();
    engine.put(b"{}", &[slow]).unwrap();
    let line: Line<ToEngine, ToApp> = Line::new(app);
    let start = Instant::now();
    drop(line);
    assert!(start.elapsed() < SOON, "{:?}", start.elapsed());
}

#[test]
fn what_is_no_surface_holds_nobody_up() {
    let port = Port::new().unwrap();
    // By itself, and behind one that is a surface: what one message brought goes together.
    for is_first in [true, false] {
        let (_far, slow) = slow_to_close();
        let (app, engine) = joined();
        let drawn = Surface::new(8, 8).unwrap();
        let mut rights = vec![drawn.right().unwrap(), port.right().unwrap()];
        rights.insert(if is_first { 0 } else { 2 }, slow);
        engine.put(b"{}", &rights).unwrap();
        drop(rights);
        let start = Instant::now();
        assert_eq!(next(&app).err(), Some(End::Broken("a picture that is no surface")));
        assert!(start.elapsed() < SOON, "{:?}", start.elapsed());
    }
    // One that is not even unpacked, as it is too long.
    let (_far, slow) = slow_to_close();
    let (app, engine) = joined();
    raw(&engine, lengthen, &[(slow.name(), COPY_SEND)], MESSAGE);
    drop(slow);
    let start = Instant::now();
    assert_eq!(next(&app).err(), Some(End::Broken("a message too long")));
    assert!(start.elapsed() < SOON, "{:?}", start.elapsed());
    drop(Apart::new(app));
}
