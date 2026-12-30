//! Sockets: messages with what travels beside them, and their options.
use crate::border::guest;
use crate::border::plain::{bytes_of, from_bytes, Plain};
use crate::border::scratch::Scratch;
use crate::border::thread::Thread;
use crate::errno::{Answer, Errno, EFAULT, EINVAL, EMSGSIZE, ENOBUFS, ENOMEM, ENOPROTOOPT};
use crate::journal;
use crate::layouts::network::{
    ControlHead32, ControlHead64, Group32, Group64, Message32, Message64, PacketFilter32, PacketFilter64,
};
use crate::layouts::time::{Timespec32, Timespec64, Timeval32, Timeval64};
use crate::numbers as n;
use crate::requests::pieces::{Pieces, MOST};
use crate::requests::time::{now, short_timeval, Form, STEADY_CLOCK};
use crate::requests::Args;
use crate::{ask, own};

// --- One request for all --------------------------------------------------------------------------------------

/// `socketcall`: which one, and where its values lie.
pub fn all_in_one(thread: &'static Thread, [call, place, ..]: Args) -> Answer {
    const COUNTS: [usize; 21] = [0, 3, 3, 3, 2, 3, 3, 3, 4, 4, 4, 6, 6, 2, 5, 5, 3, 3, 4, 5, 4];
    let count = *COUNTS.get(call as usize).filter(|&&count| count > 0).ok_or(EINVAL)?;
    let mut args: Args = [0; 6];
    for (i, arg) in args[..count].iter_mut().enumerate() {
        *arg = guest::read_at(place, i)?;
    }
    let [a, b, c, d, e, f] = args;
    match call {
        1 => ask!(thread, n::SOCKET, a, b, c),
        2 => ask!(thread, n::BIND, a, b, c),
        3 => ask!(thread, n::CONNECT, a, b, c),
        4 => ask!(thread, n::LISTEN, a, b),
        5 => ask!(thread, n::ACCEPT, a, b, c),
        6 => ask!(thread, n::GETSOCKNAME, a, b, c),
        7 => ask!(thread, n::GETPEERNAME, a, b, c),
        8 => ask!(thread, n::SOCKETPAIR, a, b, c, d),
        9 | 11 => ask!(thread, n::SENDTO, a, b, c, d, e, f),
        10 | 12 => ask!(thread, n::RECVFROM, a, b, c, d, e, f),
        13 => ask!(thread, n::SHUTDOWN, a, b),
        14 => set_option(thread, args),
        15 => option(thread, args),
        16 => send(thread, args),
        17 => receive(thread, args),
        18 => ask!(thread, n::ACCEPT4, a, b, c, d),
        19 => receive_several(thread, args),
        20 => send_several(thread, args),
        _ => Err(EINVAL),
    }
}

// --- What travels beside a message --------------------------------------------------------------------------------

const HEAD32: usize = size_of::<ControlHead32>();
const HEAD64: usize = size_of::<ControlHead64>();

/// Room for it in the 64-bit form.
struct Control {
    few: [u64; Control::FEW / 8],
    many: Option<Scratch>,
    size: usize,
}

impl Control {
    const FEW: usize = 4096;
    /// More than the kernel takes from anybody.
    const MOST: usize = 1 << 20;

    fn new(size: usize) -> Result<Control, Errno> {
        if size > Control::MOST {
            return Err(ENOBUFS);
        }
        let many = if size > Control::FEW { Some(Scratch::new(size.div_ceil(8))?) } else { None };
        Ok(Control { few: [0; Control::FEW / 8], many, size })
    }

    fn numbers(&mut self) -> &mut [u64] {
        match &mut self.many {
            Some(many) => many.numbers(),
            None => &mut self.few,
        }
    }

    fn write(&mut self, at: usize, bytes: &[u8]) {
        for (i, &byte) in bytes.iter().enumerate() {
            let (number, shift) = ((at + i) / 8, (at + i) % 8 * 8);
            let number = &mut self.numbers()[number];
            *number = *number & !(0xff << shift) | (byte as u64) << shift;
        }
    }

    fn read(&mut self, at: usize, into: &mut [u8]) {
        for (i, byte) in into.iter_mut().enumerate() {
            *byte = (self.numbers()[(at + i) / 8] >> ((at + i) % 8 * 8)) as u8;
        }
    }

    /// The program's items, each a head and what belongs to it, one behind the other. Every one becomes
    /// longer by the larger head and the wider spaces between them.
    fn from_program(place: u32, size: u32) -> Result<Control, Errno> {
        let size = size as usize;
        let room = size.saturating_mul(2).min(Control::MOST);
        let mut control = Control::new(room)?;
        let (mut from, mut to) = (0, 0);
        while from + HEAD32 <= size {
            let at = place.checked_add(from as u32).ok_or(EFAULT)?;
            let head: ControlHead32 = guest::read(at)?;
            let length = head.length as usize;
            if length < HEAD32 || length > size - from {
                return Err(EINVAL);
            }
            let content = length - HEAD32;
            // The longer form of what the kernel would not take either; its answer for that.
            if to + HEAD64 + content > room {
                return Err(ENOMEM);
            }
            let long =
                ControlHead64 { length: (HEAD64 + content) as u64, level: head.level, kind: head.kind };
            control.write(to, bytes_of(&long));
            let mut piece = [0u8; 64];
            let mut done = 0;
            while done < content {
                let count = (content - done).min(piece.len());
                let next = at.checked_add((HEAD32 + done) as u32).ok_or(EFAULT)?;
                guest::read_bytes(next, &mut piece[..count])?;
                control.write(to + HEAD64 + done, &piece[..count]);
                done += count;
            }
            from += length.next_multiple_of(4);
            to += (HEAD64 + content).next_multiple_of(8);
        }
        // Bytes that are not even one item.
        if to == 0 {
            return Err(EINVAL);
        }
        control.size = to;
        Ok(control)
    }

    /// The kernel's items in the program's form. Answers how much room they took, and whether something
    /// had to be left out.
    fn hand_over(&mut self, length: usize, place: u32, room: u32) -> Result<(u32, bool), Errno> {
        let (mut from, mut to) = (0, 0usize);
        let room = room as usize;
        let mut is_cut = false;
        while from + HEAD64 <= length {
            let mut head = [0u8; HEAD64];
            self.read(from, &mut head);
            let head: ControlHead64 = from_bytes(&head);
            let size = head.length as usize;
            if size < HEAD64 || size > length - from {
                break;
            }
            let mut content = Content { from: from + HEAD64, size: size - HEAD64, short: None };
            content.shorten_time(self, &head);
            is_cut |= !content.fits(room.saturating_sub(to));
            let has_room_for_one = room.saturating_sub(to) >= HEAD32 + 4;
            if room.saturating_sub(to) < HEAD32 || is_files(&head) && !has_room_for_one {
                content.close_files_after(self, &head, 0);
            } else {
                let count = content.size.min(room - to - HEAD32);
                let count = if is_files(&head) { count / 4 * 4 } else { count };
                let short =
                    ControlHead32 { length: (HEAD32 + count) as u32, level: head.level, kind: head.kind };
                let at = place.saturating_add(to as u32);
                let is_written = guest::write(at, &short)
                    .and_then(|()| content.write(self, at.saturating_add(HEAD32 as u32), count));
                // As the kernel has it, the message has come all the same: an item that cannot be written
                // is left out, and the files in it are not opened.
                if is_written.is_ok() {
                    content.close_files_after(self, &head, count);
                    to += (HEAD32 + count).next_multiple_of(4).min(room - to);
                } else {
                    content.close_files_after(self, &head, 0);
                    is_cut |= is_files(&head);
                }
            }
            from += size.next_multiple_of(8);
        }
        Ok((to as u32, is_cut))
    }
}

/// The pieces of a message. Too many of them are told with another error than elsewhere.
fn read_pieces(message: &Message32) -> Result<Pieces, Errno> {
    if message.piece_count as usize > MOST {
        return Err(EMSGSIZE);
    }
    Pieces::read(message.pieces, message.piece_count)
}

/// Open files, which the kernel has put into this process already: those that were sent, and one that
/// names the sender.
fn is_files(head: &ControlHead64) -> bool {
    const SOCKET: i32 = 1;
    const FILES: i32 = 1;
    const SENDER: i32 = 4;
    const SENDING_THREAD: i32 = 5;
    head.level == SOCKET && matches!(head.kind, FILES | SENDER | SENDING_THREAD)
}

/// The room for the kernel's items. Files that are sent are opened as far as they fit, and the rest is
/// dropped; closing one afterwards would be another thing, as it drops the program's locks on that file.
/// So for a socket that carries files the room is that in which the kernel opens as many as the program
/// has room for. Elsewhere twice as much holds any item in the longer form.
fn native_room(socket: u32, room: usize) -> usize {
    const SOL_SOCKET: u32 = 1;
    const PASSES_CREDENTIALS: u32 = 16;
    const DOMAIN: u32 = 39;
    const LOCAL: i32 = 1;
    // The ways to ask for the time, and how long the program's item is then; the kernel's has 32 bytes.
    const TIMES: [(u32, usize); 4] = [(29, 20), (35, 20), (63, 28), (64, 28)];
    const MOST_FILES: usize = 253;
    let option = |which: u32| {
        let (mut value, mut size) = (0i32, 4u32);
        own!(n::GETSOCKOPT, socket, SOL_SOCKET, which, &mut value, &mut size).map_or(0, |_| value)
    };
    if option(DOMAIN) != LOCAL {
        return room.saturating_mul(2);
    }
    // The items that the kernel puts before the files: in the program's form, and in its own.
    let (mut short, mut long) = (0, 0);
    if let Some(&(_, length)) = TIMES.iter().find(|(which, _)| option(*which) != 0) {
        (short, long) = (length, 32);
    }
    if option(PASSES_CREDENTIALS) != 0 {
        (short, long) = (short + 24, long + 32);
    }
    let left = room.saturating_sub(short);
    match left.saturating_sub(HEAD32) / 4 {
        0 => long,
        files => long + HEAD64 + 4 * files.min(MOST_FILES),
    }
}

/// What belongs to one item.
struct Content {
    from: usize,
    size: usize,
    /// In the program's form, when that is another.
    short: Option<[u8; 24]>,
}

impl Content {
    /// The first forms of the time a message came at have numbers of 32 bits in a 32-bit program.
    fn shorten_time(&mut self, control: &mut Control, head: &ControlHead64) {
        const SOCKET: i32 = 1;
        const TIMEVAL: i32 = 29;
        const TIMESPEC: i32 = 35;
        const THREE_TIMESPECS: i32 = 37;
        let count = match (head.level, head.kind) {
            (SOCKET, TIMEVAL | TIMESPEC) => 1,
            (SOCKET, THREE_TIMESPECS) => 3,
            _ => return,
        };
        let mut short = [0u8; 24];
        for i in 0..count {
            // The kernel cuts an item where its room ends: what lies behind is not its own.
            let mut long = [0u8; 16];
            let there = self.size.saturating_sub(16 * i).min(16);
            control.read(self.from + 16 * i, &mut long[..there]);
            let time: Timespec64 = from_bytes(&long);
            let time = Timespec32 { seconds: time.seconds as i32, nanoseconds: time.nanoseconds as i32 };
            short[8 * i..][..8].copy_from_slice(bytes_of(&time));
        }
        self.short = Some(short);
        self.size = 8 * count;
    }

    fn fits(&self, room: usize) -> bool {
        HEAD32 + self.size <= room
    }

    fn write(&self, control: &mut Control, to: u32, count: usize) -> Result<(), Errno> {
        if let Some(short) = &self.short {
            return guest::write_bytes(to, &short[..count]);
        }
        let mut piece = [0u8; 64];
        let mut done = 0;
        while done < count {
            let part = (count - done).min(piece.len());
            control.read(self.from + done, &mut piece[..part]);
            guest::write_bytes(to + done as u32, &piece[..part])?;
            done += part;
        }
        Ok(())
    }

    /// Those that the program does not get to know of would stay open for ever.
    fn close_files_after(&self, control: &mut Control, head: &ControlHead64, told: usize) {
        if !is_files(head) {
            return;
        }
        for at in (told..self.size).step_by(4) {
            let mut file = [0u8; 4];
            control.read(self.from + at, &mut file);
            let _ = own!(n::CLOSE, u32::from_ne_bytes(file));
        }
    }
}

// --- Messages ---------------------------------------------------------------------------------------------------------

/// How much went, and whether that was all.
struct Sent {
    count: i64,
    is_whole: bool,
}

fn send_one(thread: &Thread, socket: u32, place: u32, flags: u32) -> Result<Sent, Errno> {
    let from: Message32 = guest::read(place)?;
    let pieces = read_pieces(&from)?;
    let mut control = match from.control_length {
        0 => None,
        length => Some(Control::from_program(from.control, length)?),
    };
    let length = control.as_ref().map_or(0, |control| control.size);
    let message = Message64 {
        name: from.name as u64,
        name_length: from.name_length,
        gap: 0,
        pieces: crate::border::kernel::Arg::from(&pieces.all).address(),
        piece_count: from.piece_count as u64,
        control: match &mut control {
            Some(control) if length > 0 => {
                crate::border::kernel::Arg::from(control.numbers().first()).address()
            }
            _ => 0,
        },
        control_length: length as u64,
        flags: from.flags,
        gap_after: 0,
    };
    let count = ask!(thread, n::SENDMSG, socket, &message, flags).map_err(|error| match error {
        // For this much the kernel's two ways in give two errors.
        ENOBUFS if length > Control::FEW => ENOMEM,
        error => error,
    })?;
    let total: u64 = pieces.all.iter().take(from.piece_count as usize).map(|piece| piece.length).sum();
    Ok(Sent { count, is_whole: count as u64 >= total })
}

pub fn send(thread: &'static Thread, [socket, place, flags, ..]: Args) -> Answer {
    send_one(thread, socket, place, flags).map(|sent| sent.count)
}

fn receive_one(thread: &Thread, socket: u32, place: u32, flags: u32) -> Answer {
    const WAS_CUT: u32 = 8;
    let from: Message32 = guest::read(place)?;
    let pieces = read_pieces(&from)?;
    let room = match from.control {
        0 => 0,
        _ => native_room(socket, from.control_length as usize).min(Control::MOST),
    };
    let mut control = Control::new(room)?;
    let mut message = Message64 {
        name: from.name as u64,
        name_length: from.name_length,
        gap: 0,
        pieces: crate::border::kernel::Arg::from(&pieces.all).address(),
        piece_count: from.piece_count as u64,
        control: match room {
            0 => 0,
            _ => crate::border::kernel::Arg::from(control.numbers().first_mut()).address(),
        },
        control_length: room as u64,
        flags: 0,
        gap_after: 0,
    };
    let count = ask!(thread, n::RECVMSG, socket, &mut message, flags)?;
    let used = message.control_length as usize;
    let (length, is_cut) = control.hand_over(used, from.control, from.control_length)?;
    let told = Message32 {
        name_length: if from.name == 0 { from.name_length } else { message.name_length },
        control_length: length,
        flags: message.flags | if is_cut { WAS_CUT } else { 0 },
        ..from
    };
    guest::write(place, &told)?;
    Ok(count)
}

pub fn receive(thread: &'static Thread, [socket, place, flags, ..]: Args) -> Answer {
    receive_one(thread, socket, place, flags)
}

/// In a list of messages each is followed by how many bytes of it went.
const LIST_ENTRY: u32 = size_of::<Message32>() as u32 + 4;
const MOST_MESSAGES: u32 = 1024;

fn entry(list: u32, index: u32) -> Result<u32, Errno> {
    list.checked_add(index * LIST_ENTRY).ok_or(EFAULT)
}

fn write_count(message: u32, count: i64) -> Result<(), Errno> {
    let at = message.checked_add(size_of::<Message32>() as u32).ok_or(EFAULT)?;
    guest::write(at, &(count as u32))
}

/// An error after the first message is not told: the program sees it when it asks for the rest.
fn unless_first(index: u32, error: Errno) -> Answer {
    if index == 0 {
        Err(error)
    } else {
        Ok(index as i64)
    }
}

pub fn send_several(thread: &'static Thread, [socket, list, count, flags, ..]: Args) -> Answer {
    let count = count.min(MOST_MESSAGES);
    ask!(thread, n::SENDMMSG, socket, 0u32, 0u32, flags)?;
    let one = |i| {
        let message = entry(list, i)?;
        let sent = send_one(thread, socket, message, flags)?;
        write_count(message, sent.count)?;
        Ok(sent.is_whole)
    };
    for i in 0..count {
        match one(i) {
            // Nothing is sent after a message that did not go whole.
            Ok(false) => return Ok(i as i64 + 1),
            Ok(true) => {}
            Err(error) => return unless_first(i, error),
        }
    }
    Ok(count as i64)
}

fn receive_until(thread: &Thread, [socket, list, count, flags, limit, _]: Args, form: Form) -> Answer {
    const WAIT_FOR_ONE: u32 = 0x1_0000;
    const DO_NOT_WAIT: u32 = 0x40;
    const URGENT: u32 = 1;
    const SECOND: i64 = 1_000_000_000;
    let in_ns = |time: &Timespec64| time.seconds.saturating_mul(SECOND).saturating_add(time.nanoseconds);
    let time = form.read_if(limit)?;
    if time.is_some_and(|it| it.seconds < 0 || !(0..SECOND).contains(&it.nanoseconds)) {
        return Err(EINVAL);
    }
    let end = match time {
        Some(time) => Some(in_ns(&time).saturating_add(in_ns(&now(STEADY_CLOCK)?))),
        None => None,
    };
    ask!(thread, n::RECVMMSG, socket, 0u32, 0u32, flags, 0u32)?;
    let mut left = None;
    let mut one_flags = flags & !WAIT_FOR_ONE;
    let mut received = 0;
    for i in 0..count.min(MOST_MESSAGES) {
        let one = entry(list, i).and_then(|message| {
            let length = receive_one(thread, socket, message, one_flags)?;
            write_count(message, length).map(|()| message)
        });
        // After the first message an error ends the list, and the time that is left is still told. The
        // kernel keeps an error other than "nothing there" for the next request; that cannot be set from
        // here.
        let message = match one {
            Ok(message) => message,
            Err(error) if i == 0 => return Err(error),
            Err(_) => break,
        };
        received = i as i64 + 1;
        if flags & WAIT_FOR_ONE != 0 {
            one_flags |= DO_NOT_WAIT;
        }
        // As the kernel has it, the time is looked at only after a message came.
        if let Some(end) = end {
            let rest = (end - in_ns(&now(STEADY_CLOCK)?)).max(0);
            left = Some(Timespec64 { seconds: rest / SECOND, nanoseconds: rest % SECOND });
            if rest == 0 {
                break;
            }
        }
        let told: Message32 = guest::read(message)?;
        if told.flags & URGENT != 0 {
            break;
        }
    }
    if let Some(left) = left {
        form.write(limit, &left)?;
    }
    Ok(received)
}

pub fn receive_several(thread: &'static Thread, args: Args) -> Answer {
    receive_until(thread, args, Form::Short)
}

pub fn long_receive_several(thread: &'static Thread, args: Args) -> Answer {
    receive_until(thread, args, Form::Long)
}

// --- Options --------------------------------------------------------------------------------------------------------------

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Kind {
    Same,
    /// How long to wait, in the first form.
    Time,
    /// A filter for packets: its length, and where it lies.
    Filter,
    /// Joins or leaves a group of receivers, with so many addresses.
    Group(usize),
    /// Holds addresses, or numbers of another size.
    Unknown,
}

fn kind(level: u32, option: u32) -> Kind {
    const SOCKET: u32 = 1;
    const INTERNET: u32 = 0;
    const INTERNET_6: u32 = 41;
    const TCP: u32 = 6;
    const SCTP: u32 = 132;
    const PACKETS: u32 = 263;
    match (level, option) {
        (SOCKET, 20 | 21) => Kind::Time,
        (SOCKET, 26 | 51) => Kind::Filter,
        (INTERNET | INTERNET_6, 42 | 45) => Kind::Group(1),
        (INTERNET | INTERNET_6, 43 | 44 | 46 | 47) => Kind::Group(2),
        // A list of senders.
        (INTERNET | INTERNET_6, 48) => Kind::Unknown,
        // The tables of the kernel's packet filter. Next to them lie options of every day.
        (INTERNET | INTERNET_6, 64 | 65) | (INTERNET, 128..=131) => Kind::Unknown,
        // Encrypted networks, set up by an administrator.
        (INTERNET, 16 | 17) | (INTERNET_6, 34 | 35) => Kind::Unknown,
        (PACKETS, 22) => Kind::Unknown,
        // What travels beside a message, given as an option; the same behind addresses.
        (INTERNET, 9) | (INTERNET_6, 6) | (TCP, 35) => Kind::Unknown,
        // Several addresses at once.
        (SCTP, 111) => Kind::Unknown,
        _ => Kind::Same,
    }
}

fn refuse(level: u32, option: u32) -> Answer {
    journal::refused_socket_option(level, option);
    Err(ENOPROTOOPT)
}

pub fn set_option(thread: &'static Thread, [socket, level, option, place, length, _]: Args) -> Answer {
    let is_shorter_than = |size: usize| (length as usize) < size || length as i32 <= 0;
    match kind(level, option) {
        Kind::Same => ask!(thread, n::SETSOCKOPT, socket, level, option, place, length),
        Kind::Time => {
            if is_shorter_than(size_of::<Timeval32>()) {
                return Err(EINVAL);
            }
            let time: Timeval32 = guest::read(place)?;
            let time = Timeval64 { seconds: time.seconds as i64, microseconds: time.microseconds as i64 };
            ask!(thread, n::SETSOCKOPT, socket, level, option, &time, size_of_val(&time))
        }
        Kind::Filter => {
            if length as usize != size_of::<PacketFilter32>() {
                return Err(EINVAL);
            }
            let filter: PacketFilter32 = guest::read(place)?;
            let filter = PacketFilter64 { length: filter.length, gap: [0; 3], steps: filter.steps as u64 };
            ask!(thread, n::SETSOCKOPT, socket, level, option, &filter, size_of_val(&filter))
        }
        Kind::Group(addresses) => {
            let unused = (2 - addresses) * size_of::<[u8; 128]>();
            if is_shorter_than(size_of::<Group32>() - unused) {
                return Err(EINVAL);
            }
            let mut bytes = [0u8; size_of::<Group32>()];
            guest::read_bytes(place, &mut bytes[..size_of::<Group32>() - unused])?;
            let group: Group32 = from_bytes(&bytes);
            let group = Group64 { interface: group.interface, gap: 0, addresses: group.addresses };
            ask!(thread, n::SETSOCKOPT, socket, level, option, &group, size_of_val(&group) - unused)
        }
        Kind::Unknown => refuse(level, option),
    }
}

pub fn option(thread: &'static Thread, [socket, level, option, place, length, _]: Args) -> Answer {
    match kind(level, option) {
        Kind::Time => {
            let room: i32 = guest::read(length)?;
            let mut time = Timeval64::zero();
            let mut size = size_of_val(&time) as u32;
            let answer = ask!(thread, n::GETSOCKOPT, socket, level, option, &mut time, &mut size)?;
            let short = short_timeval(&time);
            let count = size_of_val(&short).min(usize::try_from(room).map_err(|_| EINVAL)?);
            guest::write_bytes(place, &bytes_of(&short)[..count])?;
            guest::write(length, &(count as u32))?;
            Ok(answer)
        }
        // Read back, a filter is told as its steps, which are the same.
        Kind::Same | Kind::Filter => ask!(thread, n::GETSOCKOPT, socket, level, option, place, length),
        Kind::Group(_) | Kind::Unknown => refuse(level, option),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_control_buffer_keeps_what_is_written() {
        let mut control = Control::new(64).unwrap();
        control.write(3, b"hello, world");
        control.write(5, b"LL");
        let mut read = [0u8; 12];
        control.read(3, &mut read);
        assert_eq!(&read, b"heLLo, world");
    }

    #[test]
    fn a_time_that_was_cut_is_not_read_beyond() {
        // The last bytes of the room: the kernel had no more for the three times.
        let mut control = Control::new(64).unwrap();
        let from = Control::FEW - 16;
        control.write(from, bytes_of(&Timespec64 { seconds: 7, nanoseconds: 9 }));
        let head = ControlHead64 { length: 32, level: 1, kind: 37 };
        let mut content = Content { from, size: 16, short: None };
        content.shorten_time(&mut control, &head);
        assert_eq!(content.short.unwrap()[..8], [7, 0, 0, 0, 9, 0, 0, 0]);
    }

    #[test]
    fn times_in_control_items_are_shortened() {
        let mut control = Control::new(64).unwrap();
        control.write(16, bytes_of(&Timespec64 { seconds: 7, nanoseconds: 9 }));
        let head = ControlHead64 { length: 32, level: 1, kind: 35 };
        let mut content = Content { from: 16, size: 16, short: None };
        content.shorten_time(&mut control, &head);
        assert_eq!(content.size, 8);
        assert_eq!(content.short.unwrap()[..8], [7, 0, 0, 0, 9, 0, 0, 0]);
    }
}
