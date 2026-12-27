use std::process::Command;
use std::time::{Duration, Instant};

use super::*;

/// Longer than anything here takes.
const LONG: Duration = Duration::from_secs(30);
const RIGHT_SEND: u32 = 0;
const MOVE_RECEIVE: u8 = 16;

unsafe extern "C" {
    fn mach_port_get_refs(task: Name, name: Name, right: u32, refs: *mut u32) -> Code;
}

/// Both sides in this process, met. The kernel names this process as the sender, so it is the one let in.
pub(in super::super) fn joined() -> (Ports, Ports) {
    let app = Ports::new().unwrap();
    let mut engine = None;
    app.start(|| {
        engine = Some(Ports::greet()?);
        Ok(std::process::id() as libc::pid_t)
    })
    .unwrap();
    let engine = engine.unwrap();
    assert!(!app.put(b"early", &[]).unwrap(), "nobody to send to yet");
    meets(&app);
    meets(&engine);
    (app, engine)
}

/// Receives until the other side is known.
fn meets(side: &Ports) {
    while lock(&side.theirs).port.is_none() {
        assert!(nothing(side));
    }
}

fn nothing(side: &Ports) -> bool {
    side.receive(&mut Vec::new()).unwrap().is_none()
}

/// The next message, past what only the kernel and this side's own threads say.
pub(in super::super) fn next(side: &Ports) -> Result<(Vec<u8>, Vec<Right>), End> {
    let mut buffer = Vec::new();
    loop {
        if let Some((_, rights)) = side.receive(&mut buffer)? {
            return Ok((buffer, rights));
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

pub(in super::super) fn other_port() -> (impl Sized, Right) {
    let port = Port::new().unwrap();
    let right = port.right().unwrap();
    (port, right)
}

fn text(rights: usize) -> Vec<u8> {
    format!("with {rights}").into_bytes()
}

#[test]
fn messages_arrive_whole_in_order_with_their_rights() {
    let (app, engine) = joined();
    let port = Port::new().unwrap();
    for n in 0..=HANDLES {
        let rights: Vec<_> = (0..n).map(|_| port.right().unwrap()).collect();
        assert!(engine.put(&text(n), &rights).unwrap());
    }
    assert!(app.put(&vec![7; MESSAGE_BYTES], &[]).unwrap());
    for n in 0..=HANDLES {
        let (bytes, rights) = next(&app).unwrap();
        assert!(bytes == text(n) && rights.len() == n && rights.iter().all(|r| r.name() == port.0));
        assert_eq!(holds(&port) as usize, n, "those of this message, and no more");
    }
    assert_eq!(holds(&port), 0);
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
    let app = Ports::new().unwrap();
    let mut engine = None;
    app.start(|| {
        engine = Some(Ports::greet()?);
        Ok(std::process::id() as libc::pid_t)
    })
    .unwrap();
    app.shut();
    assert_eq!(next(&engine.unwrap()).err(), Some(End::Closed), "the greeting goes with the door");
}

#[test]
fn a_side_that_does_not_read_holds_nobody_up() {
    let (app, engine) = joined();
    let port = Port::new().unwrap();
    for round in 0..3 {
        let mut went = 0;
        while engine.put(b"x", &[port.right().unwrap()]).unwrap() {
            went += 1;
        }
        assert!((1..=QUEUE).contains(&went), "round {round}: {went}");
        assert_eq!(holds(&port), 0, "one that found no room leaves nothing behind");
        assert!(!engine.put(b"x", &[]).unwrap(), "still none");
        for _ in 0..went {
            next(&app).unwrap();
        }
        // The kernel says that there is room, and nothing else came.
        assert!(nothing(&engine));
    }
    assert!(engine.put(b"y", &[]).unwrap());
    engine.wake();
    assert!(nothing(&engine));
}

/// Sends to the app past everything that `put` checks.
fn raw(engine: &Ports, change: impl FnOnce(&mut Vec<u64>, &mut u32), rights: &[(Name, u8)], what: i32) {
    let to = lock(&engine.theirs).port.as_ref().unwrap().name();
    let mut room = Vec::new();
    let mut size = write(&mut room, what, (to, COPY_SEND), rights, b"{}");
    change(&mut room, &mut size);
    room.resize((size as usize).div_ceil(8).max(room.len()), 0);
    send(&mut room, size, 0, 0).unwrap();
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
            _ => "a message out of its turn",
        })), "{rule}");
        assert_eq!(holds(&port), 1, "{rule}: what came with it is given back");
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
    let mut refs = 0;
    // SAFETY: a name, and room for the answer.
    assert_ne!(unsafe { mach_port_get_refs(me(), given, RIGHT_RECEIVE, &raw mut refs) }, 0, "and is gone");
    refused("length", &|room, _| put_word(room, RIGHTS, 3000), &[], MESSAGE);
    refused("length", &|room, _| put_word(room, RIGHTS, u32::MAX), &[], MESSAGE);
    refused("short", &|room, size| {
        *size = HEADER as u32;
        put_word(room, 4, HEADER as u32);
    }, &[], MESSAGE);
    refused("long", &|room, size| {
        *size = ROOM as u32;
        room.resize(ROOM.div_ceil(8), 0);
        put_word(room, 4, ROOM as u32);
    }, &[copy], MESSAGE);
    // The kernel's words, from somebody else; and what belongs to the start.
    for what in [NO_SENDERS, SEND_POSSIBLE, DEAD_NAME, GREETING, WELCOME, 77] {
        refused("turn", &same, &[copy], what);
    }
}

#[test]
fn memory_in_a_message_is_refused() {
    let (app, engine) = joined();
    let page = vec![1u8; 4096];
    raw(&engine, |room, size| {
        // One descriptor of memory: its address, how it is copied, its kind, its length.
        let mut m = Vec::new();
        *size = write(&mut m, MESSAGE, (lock(&engine.theirs).port.as_ref().unwrap().name(), COPY_SEND), &[(0, 0), (0, 0)], b"");
        put_word(&mut m, HEADER, 1);
        // SAFETY: a place in the message, for an address.
        unsafe { m.as_mut_ptr().cast::<u8>().add(RIGHTS).cast::<usize>().write_unaligned(page.as_ptr() as usize) };
        put_word(&mut m, RIGHTS + 8, 1 << 24);
        put_word(&mut m, RIGHTS + 12, 4096);
        *room = m;
    }, &[], MESSAGE);
    assert!(matches!(next(&app).err(), Some(End::Broken(_))));
}

#[test]
fn a_stranger_is_not_let_in() {
    let app = Ports::new().unwrap();
    let mut program = None;
    let mut strangers = Vec::new();
    // This process greets, and fills the door, while the program that was started is another.
    app.start(|| {
        let door = registered()?.remove(0);
        for _ in 0..QUEUE - 1 {
            let mut room = Vec::new();
            let size = write(&mut room, 77, (door.name(), COPY_SEND), &[], b"{}");
            send(&mut room, size, 0, 0)?;
        }
        strangers.push(Ports::greet()?);
        let child = Command::new("/bin/sleep").arg("60").spawn()?;
        let pid = child.id() as libc::pid_t;
        program = Some(child);
        Ok(pid)
    })
    .unwrap();
    for _ in 0..QUEUE {
        assert!(nothing(&app));
        assert!(!app.put(b"secret", &[]).unwrap());
    }
    assert_eq!(next(&strangers[0]).err(), Some(End::Closed), "its greeting was thrown away");
    let mut program = program.unwrap();
    program.kill().unwrap();
    program.wait().unwrap();
    // It may have found no room, so another one is started, on the same line.
    std::thread::scope(|s| {
        s.spawn(|| {
            while lock(&app.door).as_ref().is_some_and(|d| !d.is_given_up) {
                assert!(nothing(&app));
            }
        });
        assert!(app.was_crowded_out(Instant::now() + LONG));
    });
    let mut engine = None;
    std::thread::scope(|s| {
        // Somebody waits here while it starts, as in an app.
        s.spawn(|| meets(&app));
        app.start(|| {
            engine = Some(Ports::greet()?);
            Ok(std::process::id() as libc::pid_t)
        })
        .unwrap();
        assert!(!app.was_crowded_out(Instant::now() + LONG));
    });
    let engine = engine.unwrap();
    meets(&engine);
    assert!(app.put(b"hello", &[]).unwrap());
    assert_eq!(next(&engine).unwrap().0, b"hello");
}

#[test]
fn a_program_that_ends_outside_is_the_end() {
    for (strangers, waits) in [(false, true), (true, false)] {
        let app = Ports::new().unwrap();
        let mut program = None;
        app.start(|| {
            if strangers {
                Ports::greet()?;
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
    let engine = Ports::greet().unwrap();
    assert!(registered().unwrap().is_empty(), "what this program starts gets nothing");
    if role == "greets" {
        return;
    }
    let (bytes, rights) = next(&engine).unwrap();
    engine.put(&bytes, &rights).unwrap();
    // Until it is killed, or the app is gone.
    assert_eq!(next(&engine).err(), Some(End::Closed));
}

#[test]
fn a_program_is_let_in_and_its_end_is_seen() {
    for role in ["greets", "answers", "is killed"] {
        let app = Ports::new().unwrap();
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
        if role != "greets" {
            let port = Port::new().unwrap();
            let right = port.right().unwrap();
            while !app.put(b"there and back", std::slice::from_ref(&right)).unwrap() {
                assert!(nothing(&app));
            }
            let (bytes, rights) = next(&app).unwrap();
            assert!(bytes == b"there and back" && rights.len() == 1 && rights[0].name() == port.0, "{role}");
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
        assert_eq!(program.wait().unwrap().success(), role != "is killed", "{role}");
        assert!(since.elapsed() < Duration::from_secs(5), "{role}: told by the kernel, not by a clock");
    }
}
