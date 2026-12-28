//! The ports that carry the messages (macOS): one of each side's. The kernel keeps messages apart, and
//! takes the rights to a message's pictures along with it.
//!
//! **How the two meet.** A program inherits the ports that its parent has registered. So does every other
//! program that is started at that moment, by whatever part of the app, so what is registered is a door
//! only: a port for one greeting. The kernel says who sent a message, and one from anybody but the
//! program that we started is thrown away. The greeting brings a right to answer it, once, and the answer
//! brings both ports, the one to receive from and a right to the other. Then the door is gone. The app makes
//! both, so it never sends to a port that the engine names, but for that answer. Nobody else ever holds a right
//! to either port, so the kernel tells each side when the other is gone.
//!
//! What a side sent before it went is read first: the kernel's word that nobody is left to send comes
//! into the same queue, behind it.
//!
//! **What comes with a message stays in it until it is known to be a surface's.** A right may stand for
//! anything, as a file that takes its time to close. So a message that is not taken is given back whole, on a
//! thread that nobody waits for: that is `Received`'s end. A port that others may send to is [`Apart`], as it goes
//! with all that waits in it.

use std::io;
use std::mem;
use std::ops::Range;
use std::sync::{Condvar, Mutex, MutexGuard, PoisonError};
use std::time::Instant;

use super::channel::{AGAIN, Put};
use super::closing::{Apart, let_go};
use super::{End, HANDLES, MESSAGE_BYTES, Surface};

/// A port's name in this process.
pub(super) type Name = u32;
type Code = i32;

/// Messages of one side that the kernel holds before it says that there is no room.
const QUEUE: i32 = 64;
/// How long the engine waits for room at the door, in milliseconds: strangers may have filled it.
const AT_THE_DOOR: u32 = 3000;
/// Messages of strangers at one door before it is given up. What each brings may take a thread to close.
const STRANGERS: u32 = 16;

/// What a message of ours is, in its header.
const MESSAGE: i32 = 1;
const GREETING: i32 = 2;
const WELCOME: i32 = 3;

// A message: the header (24 bytes), the number of its rights, 12 bytes for each, the length of the text,
// the text, and then what the kernel says of the sender. All in the machine's own order.
const HEADER: usize = 24;
const RIGHTS: usize = HEADER + 4;
const RIGHT: usize = 12;
const TRAILER: usize = 52;
const ROOM: usize = RIGHTS + HANDLES * RIGHT + 4 + MESSAGE_BYTES + TRAILER;

// <mach/message.h>, <mach/port.h>, <mach/notify.h>, <mach/task_info.h>
const SEND: Code = 0x1;
const RECEIVE: Code = 0x2;
const SEND_TIMEOUT: Code = 0x10;
const RECEIVE_TIMEOUT: Code = 0x100;
const SEND_NOTIFY: Code = 0x80;
/// What is longer than any message of ours stays where it is, and goes with its port.
const LARGE_STAYS: Code = 0x4;
/// The trailer that names the sender (MACH_RCV_TRAILER_AUDIT).
const WHO: Code = 3 << 24;
const IS_COMPLEX: u32 = 0x8000_0000;
const MOVE_RECEIVE: u8 = 16;
const MOVE_SEND: u8 = 17;
const MOVE_SEND_ONCE: u8 = 18;
const COPY_SEND: u8 = 19;
const MAKE_SEND: u8 = 20;
const MAKE_SEND_ONCE: u8 = 21;
const SEND_TIMED_OUT: Code = 0x1000_0004;
const SEND_INVALID_DEST: Code = 0x1000_0003;
const SEND_NO_BUFFER: Code = 0x1000_000d;
const RECEIVE_TIMED_OUT: Code = 0x1000_4003;
const RECEIVE_TOO_LARGE: Code = 0x1000_4004;
/// Not all that came with it could be unpacked, for the reasons in `WHY`: the rest is there, or only where it came.
const RECEIVE_BODY: Code = 0x1000_400c;
const RECEIVE_HEADER: Code = 0x1000_400b;
const WHY: Code = 0x3e00;
const RIGHT_RECEIVE: u32 = 1;
const RIGHT_PORT_SET: u32 = 3;
const LIMITS_INFO: Code = 1;
const SEND_POSSIBLE: i32 = 0o102;
const NO_SENDERS: i32 = 0o106;
const DEAD_NAME: i32 = 0o110;
const TASK_AUDIT_TOKEN: u32 = 15;

unsafe extern "C" {
    static mach_task_self_: Name;
    fn mach_msg(message: *mut u64, options: Code, sent: u32, room: u32, from: Name, ms: u32, notify: Name) -> Code;
    fn mach_msg_destroy(message: *mut u64);
    fn mach_port_allocate(task: Name, right: u32, name: *mut Name) -> Code;
    fn mach_port_deallocate(task: Name, name: Name) -> Code;
    fn mach_port_mod_refs(task: Name, name: Name, right: u32, by: i32) -> Code;
    fn mach_port_insert_right(task: Name, name: Name, right: Name, how: u32) -> Code;
    fn mach_port_insert_member(task: Name, name: Name, set: Name) -> Code;
    fn mach_port_extract_member(task: Name, name: Name, set: Name) -> Code;
    fn mach_port_set_attributes(task: Name, name: Name, flavor: Code, info: *const i32, count: u32) -> Code;
    fn mach_port_request_notification(task: Name, name: Name, what: i32, sync: u32, to: Name, how: u32, before: *mut Name) -> Code;
    fn mach_ports_register(task: Name, ports: *const Name, count: u32) -> Code;
    fn mach_ports_lookup(task: Name, ports: *mut *mut Name, count: *mut u32) -> Code;
    fn vm_deallocate(task: Name, at: usize, size: usize) -> Code;
    fn task_name_for_pid(task: Name, pid: libc::pid_t, name: *mut Name) -> Code;
    fn task_info(task: Name, flavor: u32, info: *mut u32, count: *mut u32) -> Code;
}

fn me() -> Name {
    // SAFETY: set before any code of ours runs, and never changed.
    unsafe { mach_task_self_ }
}

fn ok(code: Code) -> io::Result<()> {
    if code == 0 { Ok(()) } else { Err(io::Error::other(format!("mach: {code:#x}"))) }
}

fn lock<T>(m: &Mutex<T>) -> MutexGuard<'_, T> {
    // Nothing of ours panics while it holds one; if something did, what is in it is still whole.
    m.lock().unwrap_or_else(PoisonError::into_inner)
}

/// A right to send to a port. Dropped, it is given back.
pub struct Right(Name);

/// What a message takes along.
pub type Handle = Right;

impl Right {
    /// Takes over a right that the system gave to the caller.
    pub fn new(name: Name) -> Option<Right> {
        // 0 is no port, and all ones is one that is gone.
        (name != 0 && name != Name::MAX).then_some(Right(name))
    }

    pub fn name(&self) -> Name {
        self.0
    }
}

impl Drop for Right {
    fn drop(&mut self) {
        // SAFETY: a right that is ours.
        unsafe { mach_port_deallocate(me(), self.0) };
    }
}

/// A port of ours. Dropped, it is gone with all that waits in it.
struct Port(Name);

impl Port {
    fn new() -> io::Result<Port> {
        let mut name = 0;
        // SAFETY: a new name into a variable of ours.
        ok(unsafe { mach_port_allocate(me(), RIGHT_RECEIVE, &raw mut name) })?;
        let (port, most) = (Port(name), QUEUE);
        // SAFETY: one number, as this flavor has.
        ok(unsafe { mach_port_set_attributes(me(), name, LIMITS_INFO, &raw const most, 1) })?;
        Ok(port)
    }

    /// The kernel says into the port itself when nobody is left who may send to it, once so many rights to it
    /// have been made: at once, if that is so already.
    fn tells_when_left(&self, made: u32) -> io::Result<()> {
        self.tells(self.0, NO_SENDERS, made)
    }

    /// Has the kernel say here what becomes of `port`, once.
    fn tells(&self, port: Name, what: i32, sync: u32) -> io::Result<()> {
        let mut before = 0;
        // SAFETY: names of ours, and room for the right that an earlier request had.
        ok(unsafe { mach_port_request_notification(me(), port, what, sync, self.0, MAKE_SEND_ONCE.into(), &raw mut before) })?;
        drop(Right::new(before));
        Ok(())
    }

    fn right(&self) -> io::Result<Right> {
        // SAFETY: a port of ours; the right made is ours too.
        ok(unsafe { mach_port_insert_right(me(), self.0, self.0, MAKE_SEND.into()) })?;
        Ok(Right(self.0))
    }
}

impl Drop for Port {
    fn drop(&mut self) {
        // SAFETY: a port that is ours.
        unsafe { mach_port_mod_refs(me(), self.0, RIGHT_RECEIVE, -1) };
    }
}

/// Several ports heard as one.
struct Set(Name);

impl Set {
    fn new(ports: &[&Port]) -> io::Result<Set> {
        let mut name = 0;
        // SAFETY: a new name into a variable of ours.
        ok(unsafe { mach_port_allocate(me(), RIGHT_PORT_SET, &raw mut name) })?;
        let set = Set(name);
        ports.iter().try_for_each(|p| set.takes(p))?;
        Ok(set)
    }

    fn takes(&self, port: &Port) -> io::Result<()> {
        // SAFETY: a port and a set of ours.
        ok(unsafe { mach_port_insert_member(me(), port.0, self.0) })
    }

    fn hears(&self, port: Apart<Port>) -> io::Result<Heard> {
        self.takes(&port)?;
        Ok(Heard { port, set: self.0 })
    }
}

/// A port that is heard for as long as this is there, and no moment longer: closing it may take any time.
struct Heard {
    port: Apart<Port>,
    set: Name,
}

impl Drop for Heard {
    fn drop(&mut self) {
        // SAFETY: a port of ours, and the set that it is in.
        unsafe { mach_port_extract_member(me(), self.port.0, self.set) };
    }
}

impl Drop for Set {
    fn drop(&mut self) {
        // SAFETY: a set that is ours.
        unsafe { mach_port_mod_refs(me(), self.0, RIGHT_PORT_SET, -1) };
    }
}

/// Who a process is: its number, and which of all that had that number (`audit_token_t`).
type Who = [u32; 8];
/// Where the number is in it: 0 for the kernel.
const PID: usize = 5;

/// The process of that number, and the port that stands for it. That one allows questions, and no more.
fn who_is(pid: libc::pid_t) -> Option<(Who, Right)> {
    let (mut task, mut who, mut count) = (0, Who::default(), 8);
    // SAFETY: rooms of ours, and their size.
    unsafe {
        ok(task_name_for_pid(me(), pid, &raw mut task)).ok()?;
        let task = Right::new(task)?;
        ok(task_info(task.0, TASK_AUDIT_TOKEN, who.as_mut_ptr(), &raw mut count)).ok()?;
        (count == 8).then_some((who, task))
    }
}

/// Where the program that we started is let in.
struct Door {
    at: Heard,
    /// Where the program will receive, and the right to send there.
    yours: (Port, Right),
    who: Who,
    /// Dies with the program.
    program: Right,
    /// How many messages of theirs came.
    strangers: u32,
    /// Somebody asks, or will ask, whether another start is right.
    is_awaited: bool,
}

/// One side's end.
pub struct Way {
    /// Where the other side sends to.
    mine: Port,
    /// Where the kernel and this side's own threads say that there is something to do. Nobody else gets a
    /// right to it.
    news: Port,
    /// Goes before the set that hears it.
    door: Mutex<Entry>,
    all: Set,
    /// Something became of the door.
    turns: Condvar,
    theirs: Mutex<Theirs>,
    /// For the thread that receives.
    room: Mutex<Vec<u64>>,
}

#[derive(Default)]
struct Entry {
    door: Option<Door>,
    /// Strangers have cost the program its door, and another start is right.
    is_given_up: bool,
    /// This side has ended: there is no other door.
    is_shut: bool,
}

#[derive(Default)]
struct Theirs {
    /// None until the two have met, and after the end.
    port: Option<Right>,
    /// The kernel was asked to say when there is room.
    is_asked: bool,
    room: Vec<u64>,
}

/// Which ports are registered is one thing of the whole process.
static STARTS: Mutex<()> = Mutex::new(());

impl Way {
    /// The app's side.
    pub fn new() -> io::Result<Way> {
        let mine = Port::new()?;
        // Before the first right is made, so it cannot be missed: it counts from the first one on.
        mine.tells_when_left(1)?;
        Way::over(mine, None)
    }

    fn over(mine: Port, port: Option<Right>) -> io::Result<Way> {
        let news = Port::new()?;
        let all = Set::new(&[&mine, &news])?;
        let theirs = Mutex::new(Theirs { port, ..Theirs::default() });
        Ok(Way { mine, news, door: Mutex::default(), all, turns: Condvar::new(), theirs, room: Mutex::default() })
    }

    /// The app's side: runs `start`, which starts the engine's program and gives back its number. Whoever
    /// receives here lets it in, and nobody else. [`Way::was_crowded_out`] is to be asked next.
    pub fn start(&self, start: impl FnOnce() -> io::Result<libc::pid_t>) -> io::Result<()> {
        let (port, yours) = (Apart::new(Port::new()?), Port::new()?);
        let (way, right) = (port.right()?, yours.right()?);
        let pid = {
            let _alone = lock(&STARTS);
            // A library in the app may have some of its own there.
            let before = registered()?;
            register(&[way.name()])?;
            let started = start();
            register(&before.iter().map(|r| r.as_ref().map_or(0, Right::name)).collect::<Vec<_>>())?;
            started?
        };
        drop(way);
        let (who, program) = who_is(pid).ok_or_else(|| io::Error::other("the program ended at once"))?;
        let mut entry = lock(&self.door);
        if entry.is_shut {
            // Nobody receives here any more.
            return Err(io::ErrorKind::BrokenPipe.into());
        }
        self.news.tells(program.name(), DEAD_NAME, 1)?;
        let at = self.all.hears(port)?;
        entry.door = Some(Door { at, yours: (yours, right), who, program, strangers: 0, is_awaited: true });
        Ok(())
    }

    /// Waits until the program is let in, or then at most. True when the door was given up: too many strangers
    /// came, or some did and the program ended outside, where they may have left it no room. One more start is
    /// right then. In every other case its end is the end of what is received here too.
    pub fn was_crowded_out(&self, until: Instant) -> bool {
        let mut entry = lock(&self.door);
        while entry.door.is_some() && Instant::now() < until {
            let left = until.saturating_duration_since(Instant::now());
            entry = self.turns.wait_timeout(entry, left).unwrap_or_else(PoisonError::into_inner).0;
        }
        if let Some(d) = &mut entry.door {
            d.is_awaited = false;
        }
        mem::take(&mut entry.is_given_up)
    }

    /// Nothing more is heard at this door, and what waits there goes with it.
    fn give_up(&self, entry: &mut Entry) -> Result<(), End> {
        entry.is_given_up = entry.door.take().is_some_and(|d| d.is_awaited);
        self.turns.notify_all();
        if entry.is_given_up { Ok(()) } else { Err(End::Broken("no room at the door")) }
    }

    /// One more message that a stranger sent.
    fn stranger(&self, entry: &mut Entry) -> Result<(), End> {
        let Some(d) = &mut entry.door else { return Ok(()) };
        d.strangers += 1;
        if d.strangers < STRANGERS { Ok(()) } else { self.give_up(entry) }
    }

    /// The engine's side: greets the app that started this program, and waits until it is let in. When it
    /// never is, the kernel says so: it tells who greeted that the right to answer was given back.
    pub fn greet() -> io::Result<Way> {
        Way::enter(&Way::knock()?)
    }

    /// Greets. The answer comes to the port.
    fn knock() -> io::Result<Port> {
        let answer = Port::new()?;
        let door = registered()?.into_iter().flatten().next().ok_or_else(|| io::Error::other("no app started this program"))?;
        // What this program starts gets none of it.
        register(&[])?;
        let mut room = Vec::new();
        let size = write(&mut room, GREETING, (door.name(), COPY_SEND), &[(answer.0, MAKE_SEND_ONCE)], &[]);
        send(&mut room, size, 0, AT_THE_DOOR)?;
        Ok(answer)
    }

    fn enter(answer: &Port) -> io::Result<Way> {
        let mut room = vec![0; ROOM.div_ceil(8)];
        // SAFETY: `room` has the size that is said.
        ok(unsafe { mach_msg(room.as_mut_ptr(), RECEIVE | WHO, 0, ROOM as u32, answer.0, 0, 0) })?;
        let mut m = Received { room: &mut room, is_taken: false };
        let is_welcome = m.word(20) as i32 == WELCOME;
        let (mine, port) = match m.parts() {
            Ok((_, rights)) if is_welcome && rights.iter().map(|r| r.1).eq([MOVE_RECEIVE, MOVE_SEND]) => {
                m.is_taken = true;
                (Port(rights[0].0), Right(rights[1].0))
            }
            _ => return Err(io::Error::other("the app did not let this program in")),
        };
        // The first right to it was made by the app, which may be gone since.
        mine.tells_when_left(0)?;
        Way::over(mine, Some(port))
    }

    /// There is no room either before the two have met.
    pub fn put(&self, message: &[u8], rights: &[Right]) -> Result<Put, End> {
        let mut theirs = lock(&self.theirs);
        let Theirs { port: Some(port), is_asked, room } = &mut *theirs else { return Ok(Put::Full) };
        let rights: Vec<_> = rights.iter().map(|r| (r.name(), COPY_SEND)).collect();
        loop {
            let size = write(room, MESSAGE, (port.name(), COPY_SEND), &rights, message);
            match send(room, size, if *is_asked { SEND_NOTIFY } else { 0 }, 0) {
                Ok(()) => return Ok(Put::Sent),
                Err(e) if e.kind() == io::ErrorKind::BrokenPipe => return Err(End::Closed),
                Err(e) if e.kind() == io::ErrorKind::OutOfMemory => return Ok(Put::Refused),
                Err(e) if e.kind() != io::ErrorKind::WouldBlock => return Err(End::Broken("the system does not send it")),
                // With the request made, a message that finds no room has the kernel say when there is some.
                Err(_) if *is_asked => return Ok(Put::Full),
                Err(_) => {
                    self.news.tells(port.name(), SEND_POSSIBLE, 0).map_err(|_| End::Closed)?;
                    *is_asked = true;
                }
            }
        }
    }

    /// Waits for something, and takes one message into `buffer`. `None` when it was something else, as
    /// room for what is left here: the kernel says that by itself, but for what it refused.
    pub fn receive(&self, buffer: &mut Vec<u8>, left: Put) -> Result<Option<(usize, Vec<Surface>)>, End> {
        let mut room = lock(&self.room);
        room.resize(ROOM.div_ceil(8), 0);
        let (options, most) = if matches!(left, Put::Refused) { (RECEIVE_TIMEOUT, AGAIN.as_millis() as u32) } else { (0, 0) };
        // SAFETY: `room` has the size that is said. The set is there as long as `self`.
        let code = unsafe { mach_msg(room.as_mut_ptr(), RECEIVE | WHO | LARGE_STAYS | options, 0, ROOM as u32, self.all.0, most, 0) };
        match code {
            0 => {}
            RECEIVE_TIMED_OUT => return Ok(None),
            // While there is a door, both are a stranger's: nobody has a right to this side's own port yet.
            RECEIVE_TOO_LARGE => {
                let mut entry = lock(&self.door);
                if entry.door.is_none() {
                    return Err(End::Broken("a message too long"));
                }
                return self.give_up(&mut entry).map(|()| None);
            }
            _ if matches!(code & !WHY, RECEIVE_BODY | RECEIVE_HEADER) => {
                // What was unpacked is given back as with any message that is not taken. Without a header nothing was.
                if code & !WHY == RECEIVE_BODY {
                    drop(Received { room: &mut room, is_taken: false });
                }
                let mut entry = lock(&self.door);
                if entry.door.is_none() {
                    return Err(End::Broken("a message that cannot be unpacked"));
                }
                return self.stranger(&mut entry).map(|()| None);
            }
            _ => return Err(End::Broken("the system does not receive it")),
        }
        let mut m = Received { room: &mut room, is_taken: false };
        let (at, what, who) = (m.word(12), m.word(20) as i32, m.who());
        if at == self.news.0 {
            return self.hear(what, &m).map(|()| None);
        }
        let mut entry = lock(&self.door);
        if entry.door.as_ref().is_some_and(|d| d.at.port.0 == at) {
            return match entry.door.take_if(|d| d.who == who) {
                Some(door) => self.let_in(door, what, &mut m),
                None => self.stranger(&mut entry),
            }
            .map(|()| None);
        }
        drop(entry);
        // From a door that has gone meanwhile: anybody may have sent it.
        if at != self.mine.0 {
            return Ok(None);
        }
        if what == NO_SENDERS && who[PID] == 0 {
            return Err(End::Closed);
        }
        if what != MESSAGE {
            return Err(End::Broken("a message out of its turn"));
        }
        let (text, rights) = m.parts()?;
        if rights.iter().any(|r| r.1 != MOVE_SEND) {
            return Err(End::Broken("a right of another kind"));
        }
        // Until all of them are known, they stay the message's.
        let surfaces = rights.iter().map(|r| Surface::of(r.0)).collect::<Option<Vec<_>>>().ok_or(End::Broken("a picture that is no surface"))?;
        m.is_taken = true;
        rights.into_iter().for_each(|r| drop(Right(r.0)));
        buffer.clear();
        buffer.extend_from_slice(&m.bytes()[text]);
        Ok(Some((buffer.len(), surfaces)))
    }

    /// Answers our program's greeting, and the door is gone. The caller holds its lock.
    fn let_in(&self, Door { yours: (yours, right), .. }: Door, what: i32, m: &mut Received) -> Result<(), End> {
        self.turns.notify_all();
        if what != GREETING {
            return Err(End::Broken("a message out of its turn"));
        }
        if m.word(RIGHTS) == Name::MAX {
            // Whoever sent it is gone since.
            return Err(End::Closed);
        }
        // A right for one answer is made from a port that its maker receives from. So it is no file's and no
        // other program's, sending to it never waits, and nothing is left of it after.
        let (_, rights) = m.parts()?;
        let &[(answer, MOVE_SEND_ONCE)] = &rights[..] else { return Err(End::Broken("a greeting without its answer's port")) };
        let mut room = Vec::new();
        let size = write(&mut room, WELCOME, (answer, MOVE_SEND_ONCE), &[(yours.0, MOVE_RECEIVE), (self.mine.0, MAKE_SEND)], &[]);
        // The answer takes both along, or gives them back.
        m.is_taken = true;
        mem::forget(yours);
        send(&mut room, size, 0, 0).map_err(|_| End::Closed)?;
        lock(&self.theirs).port = Some(right);
        Ok(())
    }

    fn hear(&self, what: i32, m: &Received) -> Result<(), End> {
        match what {
            SEND_POSSIBLE => lock(&self.theirs).is_asked = false,
            DEAD_NAME => {
                // The kernel gave one more hold on that name along.
                let name = Right(m.word(HEADER + 8));
                let mut entry = lock(&self.door);
                if let Some(d) = entry.door.as_ref().filter(|d| d.program.name() == name.name()) {
                    if d.strangers == 0 || !d.is_awaited {
                        return Err(End::Closed);
                    }
                    return self.give_up(&mut entry);
                }
            }
            _ => {}
        }
        Ok(())
    }

    /// Wakes the thread that receives.
    pub(super) fn wake(&self) {
        let mut room = Vec::new();
        let size = write(&mut room, MESSAGE, (self.news.0, MAKE_SEND), &[], &[]);
        // Without room it is awake already.
        send(&mut room, size, 0, 0).ok();
    }

    /// Nothing more is sent. The other side reads what was sent, and then its end.
    pub(super) fn shut(&self) {
        // First the door, as the port comes from there, under its lock.
        *lock(&self.door) = Entry { is_shut: true, ..Entry::default() };
        lock(&self.theirs).port = None;
        self.turns.notify_all();
        self.wake();
    }
}

/// A message as the kernel wrote it. Dropped, all that came with it is given back, which may take any time.
struct Whole(Vec<u64>);

impl Drop for Whole {
    fn drop(&mut self) {
        // SAFETY: a message as the kernel wrote it, and nothing in it is anybody else's by now.
        unsafe { mach_msg_destroy(self.0.as_mut_ptr()) };
    }
}

/// A message that came. Unless it was taken, all that came with it goes to a thread that nobody waits for.
struct Received<'a> {
    room: &'a mut Vec<u64>,
    is_taken: bool,
}

impl Received<'_> {
    fn bytes(&self) -> &[u8] {
        // SAFETY: the same memory, all of it written once.
        unsafe { std::slice::from_raw_parts(self.room.as_ptr().cast(), self.room.len() * 8) }
    }

    fn word(&self, at: usize) -> u32 {
        u32::from_ne_bytes(self.bytes()[at..at + 4].try_into().expect("four bytes"))
    }

    /// The kernel's word on who sent it, which stands behind the message.
    fn who(&self) -> Who {
        let behind = (self.word(4) as usize).next_multiple_of(4) + TRAILER - size_of::<Who>();
        std::array::from_fn(|i| self.word(behind + i * 4))
    }

    /// Where its text is, and its rights with the kind of each, which stay the message's. Anything but a text
    /// and rights is refused: memory, a wish for an answer.
    fn parts(&self) -> Result<(Range<usize>, Vec<(Name, u8)>), End> {
        let size = self.word(4) as usize;
        if size < RIGHTS + 4 {
            return Err(End::Broken("a message too short"));
        }
        // Without the mark the kernel looked at none of them, and the names are numbers that the sender made up.
        let (count, is_complex) = (self.word(HEADER) as usize, self.word(0) & IS_COMPLEX != 0);
        if count > HANDLES || is_complex != (count > 0) || self.word(8) != 0 {
            return Err(End::Broken("rights that a message does not have"));
        }
        let text = RIGHTS + count * RIGHT + 4;
        if size < text {
            return Err(End::Broken("a message too short"));
        }
        let rights: Vec<_> = (0..count).map(|i| RIGHTS + i * RIGHT).map_while(|at| {
            // What it is stands in the same place for every kind; 0 is a port.
            let (name, is_port) = (self.word(at), self.bytes()[at + 11] == 0);
            (is_port && name != 0 && name != Name::MAX).then_some((name, self.bytes()[at + 10]))
        }).collect();
        if rights.len() < count {
            return Err(End::Broken("a right of another kind"));
        }
        let length = self.word(text - 4) as usize;
        if length > MESSAGE_BYTES || (text + length).next_multiple_of(4) != size {
            return Err(End::Broken("a text of another length"));
        }
        Ok((text..text + length, rights))
    }
}

impl Drop for Received<'_> {
    fn drop(&mut self) {
        let has_rights = self.word(0) & IS_COMPLEX != 0 || self.word(8) != 0;
        if !self.is_taken && has_rights {
            let_go(Whole(mem::take(self.room)));
        }
    }
}

/// Writes a message for `to`, with `rights` and how each is given. Its size.
fn write(room: &mut Vec<u64>, what: i32, (to, how): (Name, u8), rights: &[(Name, u8)], text: &[u8]) -> u32 {
    let at = RIGHTS + rights.len() * RIGHT;
    let size = (at + 4 + text.len()).next_multiple_of(4);
    room.clear();
    room.resize(size.div_ceil(8), 0);
    // SAFETY: the same memory, all of it written.
    let bytes = unsafe { std::slice::from_raw_parts_mut(room.as_mut_ptr().cast::<u8>(), size) };
    let bits = u32::from(how) | if rights.is_empty() { 0 } else { IS_COMPLEX };
    for (i, word) in [bits, size as u32, to, 0, 0, what as u32, rights.len() as u32].into_iter().enumerate() {
        bytes[i * 4..][..4].copy_from_slice(&word.to_ne_bytes());
    }
    for (i, (name, how)) in rights.iter().enumerate() {
        let one = &mut bytes[RIGHTS + i * RIGHT..][..RIGHT];
        one[..4].copy_from_slice(&name.to_ne_bytes());
        one[10] = *how;
    }
    bytes[at..at + 4].copy_from_slice(&(text.len() as u32).to_ne_bytes());
    bytes[at + 4..][..text.len()].copy_from_slice(text);
    size as u32
}

/// Sends what `write` wrote, and waits at most so long for room: `WouldBlock` when there was none.
fn send(room: &mut Vec<u64>, size: u32, options: Code, ms: u32) -> io::Result<()> {
    // SAFETY: `room` holds a message of that size.
    let code = unsafe { mach_msg(room.as_mut_ptr(), SEND | SEND_TIMEOUT | options, size, 0, 0, ms, 0) };
    if code == 0 {
        return Ok(());
    }
    // A message that found no room comes back, with rights of its own to all that it names.
    // SAFETY: a message, as we or the kernel wrote it.
    unsafe { mach_msg_destroy(room.as_mut_ptr()) };
    Err(match code {
        SEND_TIMED_OUT => io::ErrorKind::WouldBlock.into(),
        SEND_INVALID_DEST => io::ErrorKind::BrokenPipe.into(),
        SEND_NO_BUFFER => io::ErrorKind::OutOfMemory.into(),
        _ => io::Error::other(format!("mach: {code:#x}")),
    })
}

/// What the next programs that this process starts are given.
fn register(ports: &[Name]) -> io::Result<()> {
    // SAFETY: a list and its length.
    ok(unsafe { mach_ports_register(me(), ports.as_ptr(), ports.len() as u32) })
}

/// What this process has registered, or its parent when it started this process, each in its place.
fn registered() -> io::Result<Vec<Option<Right>>> {
    let (mut list, mut count) = (std::ptr::null_mut(), 0);
    // SAFETY: the system makes the list, its rights are ours, and the memory is given back.
    unsafe {
        ok(mach_ports_lookup(me(), &raw mut list, &raw mut count))?;
        let ports = (0..count as usize).map(|i| Right::new(*list.add(i))).collect();
        vm_deallocate(me(), list as usize, count as usize * size_of::<Name>());
        Ok(ports)
    }
}

#[cfg(test)]
#[path = "ports_tests.rs"]
pub(super) mod tests;
