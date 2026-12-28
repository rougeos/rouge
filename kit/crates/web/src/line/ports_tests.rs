use std::ffi::c_void;
use std::os::fd::AsRawFd;
use std::process::Command;
use std::time::{Duration, Instant};

use super::super::Line;
use super::super::message::tests::alone;
use super::super::message::{ToApp, ToEngine};
use super::*;

/// Longer than anything here takes.
const LONG: Duration = Duration::from_secs(30);
/// Sooner than what is slow to close is closed.
pub(in super::super) const SOON: Duration = Duration::from_secs(5);
const RIGHT_SEND: u32 = 0;

unsafe extern "C" {
    fn mach_port_get_refs(task: Name, name: Name, right: u32, refs: *mut u32) -> Code;
    fn mach_port_get_attributes(task: Name, name: Name, flavor: Code, info: *mut u32, count: *mut u32) -> Code;
    fn mach_port_get_set_status(task: Name, set: Name, members: *mut *mut Name, count: *mut u32) -> Code;
    fn mach_vm_allocate(task: Name, at: *mut u64, size: u64, flags: Code) -> Code;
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

/// The door that this process was given. Rights to one port share one name, so it is the port's name too.
fn door() -> io::Result<Right> {
    Ok(registered()?.into_iter().flatten().next().unwrap())
}

/// How many messages wait at a port of this process.
fn waiting(port: Name) -> u32 {
    // `mach_port_status_t`: the fifth of its ten words.
    let (mut status, mut count) = ([0; 10], 10);
    // SAFETY: a name of ours, and room for the answer (MACH_PORT_RECEIVE_STATUS).
    ok(unsafe { mach_port_get_attributes(me(), port, 2, status.as_mut_ptr(), &raw mut count) }).unwrap();
    status[4]
}

/// How many ports a side hears.
fn heard(side: &Way) -> u32 {
    let (mut members, mut count) = (std::ptr::null_mut(), 0);
    // SAFETY: a set of ours. The list is the caller's, who gives it back.
    unsafe {
        ok(mach_port_get_set_status(me(), side.all.0, &raw mut members, &raw mut count)).unwrap();
        vm_deallocate(me(), members as usize, count as usize * size_of::<Name>());
    }
    count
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

/// A message to that port with something else than a right: where it is, what a descriptor says of itself, and
/// how much it is.
fn describes(to: Name, (at, about, length): (usize, u32, u32)) -> (Vec<u64>, u32) {
    let mut room = Vec::new();
    // Room for one of them, which is a little longer than a right's.
    let size = write(&mut room, MESSAGE, (to, COPY_SEND), &[(0, 0), (0, 0)], b"");
    put_word(&mut room, HEADER, 1);
    // SAFETY: a place in the message, for an address.
    unsafe { room.as_mut_ptr().cast::<u8>().add(RIGHTS).cast::<usize>().write_unaligned(at) };
    put_word(&mut room, RIGHTS + 8, about);
    put_word(&mut room, RIGHTS + 12, length);
    (room, size)
}

/// Memory, by its kind in the last byte, which is mapped and not copied.
const MEMORY: u32 = 1 << 24 | 1 << 8;

#[test]
fn memory_and_lists_in_a_message_are_refused() {
    let port = Port::new().unwrap();
    let own = port.right().unwrap();
    let (page, list) = (vec![1u8; 4096], [own.name(); 2]);
    let memory = (page.as_ptr() as usize, MEMORY, 4096);
    // How a right is given comes before the kind.
    let rights = (list.as_ptr() as usize, 2 << 24 | u32::from(COPY_SEND) << 16, 2);
    for it in [memory, rights] {
        let (app, engine) = joined();
        let (mut room, size) = describes(lock(&engine.theirs).port.as_ref().unwrap().name(), it);
        send(&mut room, size, 0, 0).unwrap();
        assert_eq!(next(&app).err(), Some(End::Broken("a right of another kind")));
        only(&port, 1);
    }
}

/// Not a test of its own: it leaves no room in its memory, so it has a process to itself.
#[test]
#[ignore = "started by what_cannot_be_unpacked_ends_the_line_or_is_a_strangers"]
fn a_process_without_room() {
    const MUCH: u64 = 1 << 31;
    // Pages that nobody writes to take no memory.
    let takes = |size: u64| {
        let mut at = 0;
        // SAFETY: new memory, anywhere, and room for its address.
        (unsafe { mach_vm_allocate(me(), &raw mut at, size, 1) } == 0).then_some(at)
    };
    let much = (takes(MUCH).unwrap() as usize, MEMORY, MUCH as u32);
    let app = Way::new().unwrap();
    let mut answer = None;
    app.start(|| {
        let (mut room, size) = describes(door()?.name(), much);
        send(&mut room, size, 0, 0)?;
        answer = Some(Way::knock()?);
        Ok(std::process::id() as libc::pid_t)
    })
    .unwrap();
    let mut size = 1 << 47;
    while size >= MUCH {
        if takes(size).is_none() {
            size /= 2;
        }
    }
    assert!(nothing(&app), "a stranger's, while there is a door");
    assert_eq!(lock(&app.door).door.as_ref().unwrap().strangers, 1);
    meets(&app);
    let engine = Way::enter(&answer.unwrap()).unwrap();
    let (mut room, size) = describes(lock(&engine.theirs).port.as_ref().unwrap().name(), much);
    send(&mut room, size, 0, 0).unwrap();
    assert_eq!(next(&app).err(), Some(End::Broken("a message that cannot be unpacked")));
}

#[test]
fn what_cannot_be_unpacked_ends_the_line_or_is_a_strangers() {
    alone("line::ports::tests::a_process_without_room");
}

/// Sends to the door that this process was given, past everything that `knock` does.
fn at_the_door(door: &Right, what: i32, rights: &[(Name, u8)], length: usize) -> io::Result<()> {
    let mut room = Vec::new();
    let size = write(&mut room, what, (door.name(), COPY_SEND), rights, &vec![b' '; length]);
    send(&mut room, size, 0, 0)
}

#[test]
fn a_stranger_is_not_let_in() {
    const FEW: u32 = STRANGERS - 1;
    let app = Way::new().unwrap();
    let mut program = None;
    let mut strangers = Vec::new();
    let (_far, slow) = slow_to_close();
    // This process greets, among others, while the program that was started is another.
    app.start(|| {
        let door = door()?;
        at_the_door(&door, 77, &[(slow.name(), COPY_SEND)], 2)?;
        for _ in 2..FEW {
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
    for _ in 0..FEW {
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
            while lock(&app.door).door.is_some() {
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

/// Each stranger may cost a thread, and one whose message is too long is not even read.
#[test]
fn a_door_with_too_many_strangers_is_given_up() {
    let port = Port::new().unwrap();
    let own = port.right().unwrap();
    for (strangers, length) in [(STRANGERS, 2), (1, ROOM)] {
        let begins = |app: &Way| {
            app.start(|| {
                let door = door()?;
                (0..strangers).try_for_each(|_| at_the_door(&door, 77, &[(own.name(), COPY_SEND)], length))?;
                // It lives on, and was never at the door.
                Ok(std::os::unix::process::parent_id() as libc::pid_t)
            })
            .unwrap();
        };
        let app = Way::new().unwrap();
        begins(&app);
        let start = Instant::now();
        (0..strangers).for_each(|_| assert!(nothing(&app)));
        assert!(app.was_crowded_out(start + LONG) && start.elapsed() < SOON, "{:?}", start.elapsed());
        only(&port, 1);
        // One more start, on the same line. Nobody asks for a third.
        begins(&app);
        assert!(!app.was_crowded_out(Instant::now()));
        (1..strangers).for_each(|_| assert!(nothing(&app)));
        assert_eq!(next(&app).err(), Some(End::Broken("no room at the door")));
        only(&port, 1);
    }
}

/// What waits behind the greeting, or comes in that moment, is not the engine's: by then the door is gone.
#[test]
fn what_waits_at_a_door_that_is_gone_is_not_the_engines() {
    let port = Port::new().unwrap();
    let start = |app: &Way, greets: bool| {
        let (mut answer, mut at) = (None, 0);
        app.start(|| {
            let door = door()?;
            at = door.name();
            if greets {
                answer = Some(Way::knock()?);
            }
            // Anybody may write as well as an engine does.
            at_the_door(&door, MESSAGE, &[], 2)?;
            at_the_door(&door, GREETING, &[(port.0, MAKE_SEND_ONCE)], 0)?;
            Ok(std::process::id() as libc::pid_t)
        })
        .unwrap();
        (answer, at)
    };
    for round in 0..200 {
        let app = Way::new().unwrap();
        let (answer, _) = start(&app, true);
        meets(&app);
        assert_eq!(heard(&app), 2, "round {round}: its own port and the kernel's, from then on");
        let engine = Way::enter(&answer.unwrap()).unwrap();
        engine.put(b"first", &[]).unwrap();
        assert_eq!(next(&app).unwrap().0, b"first", "round {round}");
    }
    // One that is received already when the door goes.
    let app = Way::new().unwrap();
    let (_, door) = start(&app, false);
    std::thread::scope(|s| {
        let mut entry = lock(&app.door);
        let reads = s.spawn(|| nothing(&app));
        while waiting(door) > 1 {
            std::thread::yield_now();
        }
        entry.door = None;
        drop(entry);
        assert!(reads.join().unwrap());
    });
}

/// Not a test of its own: what is registered counts for a whole process.
#[test]
#[ignore = "started by what_was_registered_before_is_there_after_a_start"]
fn a_process_with_ports_of_its_own() {
    let port = Port::new().unwrap();
    let own = port.right().unwrap();
    register(&[0, own.name()]).unwrap();
    let app = Way::new().unwrap();
    knocks(&app);
    let names: Vec<_> = registered().unwrap().iter().map(|r| r.as_ref().map_or(0, Right::name)).collect();
    assert_eq!(names[..2], [0, own.name()], "each in its place");
}

#[test]
fn what_was_registered_before_is_there_after_a_start() {
    alone("line::ports::tests::a_process_with_ports_of_its_own");
}

#[test]
fn a_greeting_brings_one_right_to_one_answer() {
    let port = Port::new().unwrap();
    let own = port.right().unwrap();
    let (once, any) = ((port.0, MAKE_SEND_ONCE), (own.name(), COPY_SEND));
    for (what, rights) in [(GREETING, &[any][..]), (GREETING, &[]), (GREETING, &[once, once]), (WELCOME, &[once]), (MESSAGE, &[])] {
        let app = Way::new().unwrap();
        app.start(|| at_the_door(&door()?, what, rights, 0).map(|()| std::process::id() as libc::pid_t)).unwrap();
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
            let door = door()?;
            answer = Some(Way::knock()?);
            at_the_door(&door, 77, &[(slow.name(), COPY_SEND)], 2)?;
            // The message holds it from here on, so closing it falls to whoever gives up the door. Dropped after
            // the start it was now and then this thread that closed it, when the door's own thread was quicker.
            drop(slow);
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
    assert!(registered().unwrap().iter().all(Option::is_none), "what this program starts gets nothing");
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
        let (mut program, mut at) = (None, 0);
        app.start(|| {
            at = door()?.name();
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
            assert!(registered().unwrap().iter().flatten().all(|r| r.name() != at), "the door is registered for the start only");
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
