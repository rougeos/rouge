//! Shared memory, semaphores and queues of messages.
//!
//! System V's have two ways in: a request each, and the older `ipc` with the kind as its first value.
use crate::address_space::SPACE;
use crate::border::guest;
use crate::border::plain::Plain;
use crate::border::scratch::Scratch;
use crate::border::thread::Thread;
use crate::errno::{Answer, Errno, EFAULT, EINVAL};
use crate::journal;
use crate::layouts::ipc::{
    Permissions32, Permissions64, Queue32, Queue64, QueueLimits32, QueueLimits64, Semaphores32, Semaphores64,
    SharedMemory32, SharedMemory64, SharedMemoryLimits32, SharedMemoryLimits64, SharedMemoryUse32,
    SharedMemoryUse64,
};
use crate::layouts::time::Timespec64;
use crate::numbers as n;
use crate::requests::time::{read_notice, Form};
use crate::requests::{halves, Args};
use crate::{ask, own};

// --- Looking at them and changing them --------------------------------------------------------------------

const REMOVE: u32 = 0;
const SET: u32 = 1;
const LOOK: u32 = 2;
const LIMITS: u32 = 3;

fn short_permissions(from: &Permissions64) -> Permissions32 {
    Permissions32 {
        key: from.key,
        user: from.user,
        group: from.group,
        creator: from.creator,
        creator_group: from.creator_group,
        mode: from.mode as u16,
        gap: 0,
        sequence: from.sequence,
        gap_after: 0,
        unused: [0; 2],
    }
}

/// What may be changed of them.
fn long_permissions(from: &Permissions32) -> Permissions64 {
    Permissions64 { user: from.user, group: from.group, mode: from.mode as u32, ..Permissions64::zero() }
}

pub fn control_semaphores(thread: &'static Thread, [id, index, command, arg, ..]: Args) -> Answer {
    const LOOK_BY_INDEX: u32 = 18;
    const LOOK_BY_INDEX_AT_ANY: u32 = 20;
    match command {
        SET => {
            let from: Semaphores32 = guest::read(arg)?;
            let mut to = Semaphores64::zero();
            to.permissions = long_permissions(&from.permissions);
            ask!(thread, n::SEMCTL, id, index, command, &to)
        }
        LOOK | LOOK_BY_INDEX | LOOK_BY_INDEX_AT_ANY => {
            let mut from = Semaphores64::zero();
            let answer = ask!(thread, n::SEMCTL, id, index, command, &mut from)?;
            let to = Semaphores32 {
                permissions: short_permissions(&from.permissions),
                used_at: halves(from.used_at as u64),
                changed_at: halves(from.changed_at as u64),
                count: from.count as u32,
                unused: [0; 2],
            };
            guest::write(arg, &to)?;
            Ok(answer)
        }
        _ => ask!(thread, n::SEMCTL, id, index, command, arg),
    }
}

pub fn control_queue(thread: &'static Thread, [id, command, place, ..]: Args) -> Answer {
    const LOOK_BY_INDEX: u32 = 11;
    const LOOK_BY_INDEX_AT_ANY: u32 = 13;
    match command {
        SET => {
            let from: Queue32 = guest::read(place)?;
            let mut to = Queue64::zero();
            to.permissions = long_permissions(&from.permissions);
            to.most_bytes = from.most_bytes as u64;
            ask!(thread, n::MSGCTL, id, command, &to)
        }
        LOOK | LOOK_BY_INDEX | LOOK_BY_INDEX_AT_ANY => {
            let mut from = Queue64::zero();
            let answer = ask!(thread, n::MSGCTL, id, command, &mut from)?;
            let to = Queue32 {
                permissions: short_permissions(&from.permissions),
                sent_at: halves(from.sent_at as u64),
                received_at: halves(from.received_at as u64),
                changed_at: halves(from.changed_at as u64),
                bytes: from.bytes as u32,
                messages: from.messages as u32,
                most_bytes: from.most_bytes as u32,
                last_sender: from.last_sender,
                last_receiver: from.last_receiver,
                unused: [0; 2],
            };
            guest::write(place, &to)?;
            Ok(answer)
        }
        // Removing takes no structure, and the one of the limits is the same in both sizes.
        _ => ask!(thread, n::MSGCTL, id, command, place),
    }
}

pub fn control_shared_memory(thread: &'static Thread, [id, command, place, ..]: Args) -> Answer {
    const LOOK_BY_INDEX: u32 = 13;
    const USE: u32 = 14;
    const LOOK_BY_INDEX_AT_ANY: u32 = 15;
    let short = |number: u64| u32::try_from(number).unwrap_or(u32::MAX);
    match command {
        SET => {
            let from: SharedMemory32 = guest::read(place)?;
            let mut to = SharedMemory64::zero();
            to.permissions = long_permissions(&from.permissions);
            ask!(thread, n::SHMCTL, id, command, &to)
        }
        LOOK | LOOK_BY_INDEX | LOOK_BY_INDEX_AT_ANY => {
            let mut from = SharedMemory64::zero();
            let answer = ask!(thread, n::SHMCTL, id, command, &mut from)?;
            let to = SharedMemory32 {
                permissions: short_permissions(&from.permissions),
                size: short(from.size),
                attached_at: halves(from.attached_at as u64),
                detached_at: halves(from.detached_at as u64),
                changed_at: halves(from.changed_at as u64),
                creator: from.creator,
                last_user: from.last_user,
                attached: from.attached as u32,
                unused: [0; 2],
            };
            guest::write(place, &to)?;
            Ok(answer)
        }
        LIMITS => {
            let mut from = SharedMemoryLimits64::zero();
            let answer = ask!(thread, n::SHMCTL, id, command, &mut from)?;
            // As the kernel has it: the first, the largest size, is told as one that a program can have.
            let mut all = from.all.map(|limit| limit as u32);
            all[0] = from.all[0].min(i32::MAX as u64) as u32;
            guest::write(place, &SharedMemoryLimits32 { all })?;
            Ok(answer)
        }
        USE => {
            let mut from = SharedMemoryUse64::zero();
            let answer = ask!(thread, n::SHMCTL, id, command, &mut from)?;
            guest::write(
                place,
                &SharedMemoryUse32 { segments: from.segments, pages: from.pages.map(short) },
            )?;
            Ok(answer)
        }
        REMOVE => ask!(thread, n::SHMCTL, id, command, 0u32),
        _ => ask!(thread, n::SHMCTL, id, command, place),
    }
}

// --- Using them -----------------------------------------------------------------------------------------------

pub fn attach(_: &'static Thread, [id, wish, flags, ..]: Args) -> Answer {
    let mut memory = SharedMemory64::zero();
    own!(n::SHMCTL, id, LOOK, &mut memory)?;
    SPACE.take().attach(id as i32, memory.size, wish, flags).map(i64::from)
}

pub fn detach(_: &'static Thread, [address, ..]: Args) -> Answer {
    SPACE.take().detach(address)
}

fn change_semaphores_until(
    thread: &Thread,
    id: u32,
    changes: u32,
    count: u32,
    limit: Option<Timespec64>,
) -> Answer {
    ask!(thread, n::SEMTIMEDOP, id, changes, count, limit.as_ref())
}

pub fn change_semaphores(thread: &'static Thread, [id, changes, count, limit, ..]: Args) -> Answer {
    change_semaphores_until(thread, id, changes, count, Form::Long.read_if(limit)?)
}

/// A message behind its kind, which is a number of 32 or of 64 bits.
struct Message {
    few: [u64; Message::FEW],
    many: Option<Scratch>,
    size: usize,
}

impl Message {
    const KIND32: u32 = 4;
    const KIND64: usize = 8;
    const FEW: usize = 1024;

    fn new(size: usize) -> Result<Message, Errno> {
        let numbers = (Message::KIND64 + size).div_ceil(8);
        let many = if numbers > Message::FEW { Some(Scratch::new(numbers)?) } else { None };
        Ok(Message { few: [0; Message::FEW], many, size })
    }

    fn numbers(&mut self) -> &mut [u64] {
        match &mut self.many {
            Some(many) => many.numbers(),
            None => &mut self.few,
        }
    }

    /// The program's memory and ours hold the same text, each behind its own kind.
    fn copy(
        &mut self,
        place: u32,
        size: usize,
        copy: impl Fn(u32, &mut [u8]) -> Result<(), Errno>,
    ) -> Answer {
        let text = place.checked_add(Message::KIND32).ok_or(EFAULT)?;
        let mut rest = size;
        let used = 1 + size.div_ceil(8);
        for (i, number) in self.numbers()[1..used].iter_mut().enumerate() {
            let count = rest.min(8);
            let mut piece = number.to_ne_bytes();
            copy(text.checked_add(8 * i as u32).ok_or(EFAULT)?, &mut piece[..count])?;
            *number = u64::from_ne_bytes(piece);
            rest -= count;
        }
        Ok(size as i64)
    }
}

/// The largest text that a message may have here, as the computer is set up.
fn most_in_message() -> usize {
    const LIMITS_OF_QUEUES: u32 = 3;
    let mut limits = [0u32; 8];
    match own!(n::MSGCTL, 0u32, LIMITS_OF_QUEUES, &mut limits) {
        Ok(_) => limits[2] as usize,
        Err(_) => i32::MAX as usize,
    }
}

/// Above this a size is held against the computer's largest before room is made for it.
const SURELY_TAKEN: usize = 8 * (Message::FEW - 1);

// The kernel is never given the program's own message: its kind is shorter than the one the kernel reads. So
// what the kernel would find wrong with it is found here, in its order.
pub fn send_message(thread: &'static Thread, [id, place, size, flags, ..]: Args) -> Answer {
    let kind = guest::read::<i32>(place)?;
    let size = usize::try_from(size as i32).map_err(|_| EINVAL)?;
    if size > SURELY_TAKEN && size > most_in_message() {
        return Err(EINVAL);
    }
    let mut message = Message::new(size)?;
    message.numbers()[0] = kind as i64 as u64;
    if message.copy(place, size, guest::read_bytes).is_err() {
        let is_wrong = size > most_in_message() || (id as i32) < 0 || kind < 1;
        return Err(if is_wrong { EINVAL } else { EFAULT });
    }
    ask!(thread, n::MSGSND, id, message.numbers().first(), size, flags)
}

pub fn receive_message(thread: &'static Thread, [id, place, size, kind, flags, _]: Args) -> Answer {
    let size = usize::try_from(size as i32).map_err(|_| EINVAL)?;
    // A program may name a room far above any message, and have less address space left than that.
    let mut message =
        Message::new(size).or_else(|_| Message::new(size.min(most_in_message().max(SURELY_TAKEN))))?;
    let size = message.size;
    let count = ask!(thread, n::MSGRCV, id, message.numbers().first_mut(), size, kind as i32, flags)?;
    guest::write(place, &(message.numbers()[0] as u32))?;
    message.copy(place, count as usize, |to, piece| guest::write_bytes(to, piece))
}

/// `ipc`: all of System V's in one request.
pub fn all_in_one(thread: &'static Thread, [call, first, second, third, place, fifth]: Args) -> Answer {
    /// The commands that take a structure say with this flag that they mean the later form of it.
    const LATER_FORM: u32 = 0x100;
    let (form, call) = (call >> 16, call & 0xffff);
    // Of the first forms none is translated: they are refused before anything is written. What a command
    // without the flag takes or tells that is the same in both forms goes on.
    let later = |command: u32, by_index: [u32; 2]| match command {
        _ if command & LATER_FORM != 0 => Ok(command & !LATER_FORM),
        _ if matches!(command, SET | LOOK) || by_index.contains(&command) => {
            journal::refused_request(117, "ipc, first form");
            Err(EINVAL)
        }
        _ => Ok(command),
    };
    match call {
        1 => change_semaphores_until(thread, first, place, second, None),
        2 => ask!(thread, n::SEMGET, first, second, third),
        3 => control_semaphores(thread, [first, second, later(third, [18, 20])?, guest::read(place)?, 0, 0]),
        4 => change_semaphores_until(thread, first, place, second, Form::Short.read_if(fifth)?),
        11 => send_message(thread, [first, place, second, third, 0, 0]),
        12 if form == 0 => {
            let [place, kind]: [u32; 2] = guest::read(place)?;
            receive_message(thread, [first, place, second, kind, third, 0])
        }
        12 => receive_message(thread, [first, place, second, fifth, third, 0]),
        13 => ask!(thread, n::MSGGET, first, second),
        14 => control_queue(thread, [first, later(second, [11, 13])?, place, 0, 0, 0]),
        21 => {
            let address = attach(thread, [first, place, second, 0, 0, 0])?;
            guest::write(third, &(address as u32)).map(|_| 0)
        }
        22 => detach(thread, [place, 0, 0, 0, 0, 0]),
        23 => ask!(thread, n::SHMGET, first, second, third),
        24 if second == LIMITS => first_limits(thread, first, place),
        24 => control_shared_memory(thread, [first, later(second, [13, 15])?, place, 0, 0, 0]),
        _ => Err(crate::errno::ENOSYS),
    }
}

/// The first form of the limits of shared memory: five numbers of the nine.
fn first_limits(thread: &'static Thread, id: u32, place: u32) -> Answer {
    let mut from = SharedMemoryLimits64::zero();
    let answer = ask!(thread, n::SHMCTL, id, LIMITS, &mut from)?;
    let [largest, smallest, segments, each, pages, ..] = from.all;
    let told = [largest.min(i32::MAX as u64), smallest, segments, each, pages].map(|it| it as u32);
    guest::write(place, &told)?;
    Ok(answer)
}

// --- POSIX's queues ---------------------------------------------------------------------------------------------

fn read_limits(from: u32) -> Result<Option<QueueLimits64>, Errno> {
    let limits = guest::read_if::<QueueLimits32>(from)?;
    Ok(limits.map(|it| QueueLimits64 { all: it.all.map(i64::from) }))
}

pub fn open_queue(thread: &'static Thread, [name, flags, mode, limits, ..]: Args) -> Answer {
    const CREATE: u32 = 0x40;
    let limits = if flags & CREATE != 0 { read_limits(limits)? } else { None };
    ask!(thread, n::MQ_OPEN, name, flags, mode, limits.as_ref())
}

pub fn queue_limits(thread: &'static Thread, [queue, new, old, ..]: Args) -> Answer {
    let new = read_limits(new)?;
    let mut before = QueueLimits64::zero();
    let answer = ask!(thread, n::MQ_GETSETATTR, queue, new.as_ref(), &mut before)?;
    guest::write_if(old, &QueueLimits32 { all: before.all.map(|it| it as i32) })?;
    Ok(answer)
}

pub fn tell_of_queue(thread: &'static Thread, [queue, notice, ..]: Args) -> Answer {
    let notice = read_notice(notice)?;
    ask!(thread, n::MQ_NOTIFY, queue, notice.as_ref())
}

fn send_until(thread: &Thread, [queue, from, size, urgency, limit, _]: Args, form: Form) -> Answer {
    ask!(thread, n::MQ_TIMEDSEND, queue, from, size, urgency, form.read_if(limit)?.as_ref())
}

fn receive_until(thread: &Thread, [queue, into, size, urgency, limit, _]: Args, form: Form) -> Answer {
    ask!(thread, n::MQ_TIMEDRECEIVE, queue, into, size, urgency, form.read_if(limit)?.as_ref())
}

pub fn send_to_queue(thread: &'static Thread, args: Args) -> Answer {
    send_until(thread, args, Form::Short)
}

pub fn long_send_to_queue(thread: &'static Thread, args: Args) -> Answer {
    send_until(thread, args, Form::Long)
}

pub fn receive_from_queue(thread: &'static Thread, args: Args) -> Answer {
    receive_until(thread, args, Form::Short)
}

pub fn long_receive_from_queue(thread: &'static Thread, args: Args) -> Answer {
    receive_until(thread, args, Form::Long)
}
