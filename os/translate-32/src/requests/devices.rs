//! Requests to devices (`ioctl`), and what controllers and keyboards tell when they are read.
//!
//! A device's request is a code: a letter for the kind of device, a number, how large its structure is,
//! and which way it goes. Most structures are the same in both sizes. `ROWS` names those kinds; what it
//! does not name is refused and gets a line in the journal, because the kernel would read a 32-bit
//! structure as a 64-bit one.
use core::ops::RangeInclusive;

use crate::border::guest;
use crate::border::plain::Plain;
use crate::border::scratch::Scratch;
use crate::border::thread::Thread;
use crate::errno::{Answer, EBADF, EFAULT, EINVAL, ENOENT, ENOTTY, ESPIPE};
use crate::journal;
use crate::layouts::devices::{
    DeviceName32, DeviceName64, DriverVersion32, DriverVersion64, GraphicsClient32, GraphicsClient64,
    InputEvent32, InputEvent64, IntelParameter32, IntelParameter64, NextPicture32, NextPicture64,
    ScreenBuffer32, ScreenBuffer64, Shake32, Shake64, ShakeAsked32, ShakeAsked64,
};
use crate::layouts::network::{Interface32, Interface64, InterfaceList32, InterfaceList64};
use crate::layouts::time::{Timespec64, Timeval64};
use crate::numbers as n;
use crate::requests::files::stat_of;
use crate::requests::time::{short_timeval, Form};
use crate::requests::Args;
use crate::{ask, own};

// --- Codes ------------------------------------------------------------------------------------------------

/// The parts of a code, as the kernel's `_IOC` puts them together.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
struct Code(u32);

impl Code {
    const fn number(self) -> u8 {
        self.0 as u8
    }

    const fn letter(self) -> u8 {
        (self.0 >> 8) as u8
    }

    const fn size(self) -> usize {
        (self.0 >> 16 & 0x3fff) as usize
    }

    /// 1: the device reads, 2: it writes, 3: both, 0: the code says neither that nor a size.
    const fn direction(self) -> u32 {
        self.0 >> 30
    }

    /// The same request with a structure of another size.
    const fn with_size_of<T>(self) -> Code {
        self.with_size(size_of::<T>())
    }

    const fn with_size(self, size: usize) -> Code {
        Code(self.0 & !(0x3fff << 16) | (size as u32) << 16)
    }
}

const fn code<T>(direction: u32, letter: u8, number: u8) -> Code {
    Code(direction << 30 | (letter as u32) << 8 | number as u32).with_size_of::<T>()
}

const WRITES: u32 = 2;
const READS: u32 = 1;
const BOTH: u32 = 3;

type Function = fn(&'static Thread, u32, Code, u32) -> Answer;

/// Those that are put into another form.
const TRANSLATED: &[(Code, Function)] = &[
    // A file's marks: the code says that a long number is passed, but it is a short one.
    (code::<u32>(WRITES, b'f', 1), long_code),
    (code::<u32>(READS, b'f', 2), long_code),
    (code::<u32>(WRITES, b'v', 1), long_code),
    (code::<u32>(READS, b'v', 2), long_code),
    // Playing a controller.
    (code::<u32>(READS, b'U', 108), long_code),
    (code::<ShakeAsked32>(BOTH, b'U', 200), begin_shake_asked),
    (code::<ShakeAsked32>(READS, b'U', 201), end_shake_asked),
    // Having a controller shake.
    (code::<Shake32>(READS, b'E', 0x80), shake),
    // Graphics.
    (code::<DriverVersion32>(BOTH, b'd', 0x00), driver_version),
    (code::<DeviceName32>(BOTH, b'd', 0x01), device_name),
    (code::<GraphicsClient32>(BOTH, b'd', 0x05), graphics_client),
    (code::<NextPicture32>(BOTH, b'd', 0x3a), next_picture),
    (code::<IntelParameter32>(BOTH, b'd', 0x46), intel_parameter),
    (code::<ScreenBuffer32>(BOTH, b'd', 0xb8), screen_buffer),
    // Networks. These codes are older than the parts.
    (Code(0x8906), time_of_message),
    (Code(0x8907), time_of_message),
    (Code(0x8912), interfaces),
    (Code(0x8946), interface_with_data),
];

/// Kinds whose structures are the same in both sizes: the letter, the numbers, whether the code says a
/// size, and what they are.
const SAME: &[(u8, RangeInclusive<u8>, SaysSize, &str)] = &[
    (0x00, 1..=2, No, "where a file's blocks lie, and how large they are"),
    (b'T', 0x01..=0x1d, No, "terminals"),
    (b'T', 0x20..=0x6f, No, "terminals, and what goes for any open file"),
    (b'T', 0x2a..=0x40, Yes, "terminals, later ones"),
    (0x15, 0x00..=0x0f, Yes, "file systems: their names"),
    (0x94, 0x09..=0x09, Yes, "files that share their blocks"),
    (0x94, 0x0d..=0x0d, Yes, "files that share a part of them"),
    (0x94, 0x31..=0x36, Yes, "a file system's label; finding the same blocks"),
    (b'X', 0x1f..=0x20, Yes, "a file's marks, later ones"),
    (b'f', 0x0b..=0x1a, Yes, "the parts of a file, and its encryption"),
    (b'f', 0x85..=0x86, Yes, "a file's seal"),
    (b'r', 0x10..=0x13, Yes, "marks on a disk with Windows' old file system"),
    (0xb7, 0x01..=0x0f, No, "namespaces"),
    (0xff, 0x01..=0x0b, Any, "processes held open"),
    (b'E', 0x01..=0xff, Yes, "controllers and keyboards"),
    (b'j', 0x01..=0x3f, Yes, "controllers, the older way"),
    (b'H', 0x04..=0x0d, Yes, "controllers, their own reports"),
    (b'U', 0x01..=0x02, No, "playing a controller: making and ending it"),
    (b'U', 0x2c..=0x2d, Yes, "playing a controller: its name"),
    (b'U', 0x64..=0x6e, Yes, "playing a controller: what it has"),
    (b'U', 0xca..=0xcb, Yes, "playing a controller: ending a shake"),
    (b'd', 0x02..=0x04, Yes, "graphics"),
    (b'd', 0x07..=0x0f, Yes, "graphics"),
    (b'd', 0x11..=0x13, Yes, "graphics"),
    (b'd', 0x1e..=0x1f, No, "graphics: being the one that draws"),
    (b'd', 0x2d..=0x2e, Yes, "graphics: memory passed between programs"),
    (b'd', 0x3b..=0x3e, Yes, "graphics: counting pictures"),
    (b'd', 0x40..=0xff, Any, "graphics: each maker's own, and screens"),
    (b'b', 0x00..=0x0f, Yes, "memory shared between devices"),
    (b'>', 0x00..=0x0f, Yes, "waiting for a device's work"),
    (b'u', 0x42..=0x43, Yes, "memory given to a device"),
    (b'N', 0x80..=0x8f, Any, "Windows' ways to wait, for Wine"),
    (b'F', 0x00..=0x00, No, "a screen's memory: its size"),
    (b'F', 0x01..=0xff, Yes, "Nvidia's driver"),
    (b'm', 0x00..=0x00, Yes, "Nvidia's driver: screens"),
];

/// Whether a code says how large its structure is.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum SaysSize {
    Yes,
    No,
    Any,
}
use SaysSize::{Any, No, Yes};

/// Codes whose size alone tells them from another device's with the same letter and number.
const SAME_EXACTLY: &[(Code, &str)] = &[
    (code::<u32>(WRITES, b'H', 1), "controllers: how long the description of their reports is"),
    (code::<[u8; 4100]>(WRITES, b'H', 2), "controllers: that description"),
    (code::<u64>(WRITES, b'H', 3), "controllers: maker and model"),
    (code::<[u8; 92]>(READS, b'U', 3), "playing a controller: maker and model"),
    (code::<[u8; 28]>(READS, b'U', 4), "playing a controller: an axis"),
    (Code(0x8010_8906), "when the last message came, later form"),
    (Code(0x8010_8907), "when the last message came, later form"),
];

/// Sockets' and networks' codes are plain numbers.
fn network(code: Code) -> Option<Function> {
    match code.0 {
        // Who gets a signal, and whether a message is marked as urgent.
        0x8901..=0x8905 | 0x894b => Some(same),
        // An interface by its name, with a value of at most sixteen bytes.
        0x8910 | 0x8911 | 0x8913..=0x891e | 0x8921..=0x8924 | 0x8927 | 0x8929 => Some(interface),
        0x8930..=0x8935 | 0x8937 | 0x8942 | 0x8943 => Some(interface),
        _ => None,
    }
}

fn is_same(code: Code) -> bool {
    let kind = if code.direction() == 0 && code.size() == 0 { No } else { Yes };
    let in_row = |(letter, numbers, sized, _): &(u8, RangeInclusive<u8>, SaysSize, &str)| {
        *letter == code.letter() && numbers.contains(&code.number()) && (*sized == kind || *sized == Any)
    };
    SAME.iter().any(in_row) || SAME_EXACTLY.iter().any(|(exact, _)| *exact == code)
}

fn find(code: Code) -> Option<Function> {
    // A program that is written for this form may already use the 64-bit code of a file's marks.
    if let Some((_, function)) = TRANSLATED.iter().find(|(translated, _)| *translated == code) {
        return Some(*function);
    }
    if is_same(code) {
        return Some(same);
    }
    network(code)
}

/// What kind of file it is, in its mode.
const KIND: u32 = 0o170000;
const CHARACTERS: u32 = 0o020000;
const BLOCKS: u32 = 0o060000;
const SOCKET: u32 = 0o140000;

pub fn control(thread: &'static Thread, [file, code, place, ..]: Args) -> Answer {
    let code = cut_to_bits(file, Code(code));
    match find(code) {
        Some(function) => function(thread, file, code, place),
        None => {
            let Some(stat) = stat_of(file) else {
                return Err(EBADF);
            };
            // An ordinary file or folder knows none of them either, so that is no gap here.
            if stat.mode & KIND == CHARACTERS || stat.mode & KIND == BLOCKS || stat.mode & KIND == SOCKET {
                journal::refused_device_request(code.0);
            }
            Err(ENOTTY)
        }
    }
}

fn same(thread: &'static Thread, file: u32, code: Code, place: u32) -> Answer {
    ask!(thread, n::IOCTL, file, code.0, place)
}

/// Only the size in the code is another.
fn long_code(thread: &'static Thread, file: u32, code: Code, place: u32) -> Answer {
    ask!(thread, n::IOCTL, file, code.with_size_of::<u64>().0, place)
}

/// Passes a structure of ours, which the device reads, fills in, or both.
fn pass<T: Plain>(thread: &Thread, file: u32, code: Code, structure: &mut T) -> Answer {
    ask!(thread, n::IOCTL, file, code.with_size_of::<T>().0, structure)
}

// --- Graphics -------------------------------------------------------------------------------------------------

fn driver_version(thread: &'static Thread, file: u32, code: Code, place: u32) -> Answer {
    let from: DriverVersion32 = guest::read(place)?;
    let mut version = DriverVersion64 {
        version: from.version,
        gap: 0,
        name_length: from.name_length as u64,
        name: from.name as u64,
        date_length: from.date_length as u64,
        date: from.date as u64,
        description_length: from.description_length as u64,
        description: from.description as u64,
    };
    let answer = pass(thread, file, code, &mut version)?;
    let told = DriverVersion32 {
        version: version.version,
        name_length: version.name_length as u32,
        date_length: version.date_length as u32,
        description_length: version.description_length as u32,
        ..from
    };
    guest::write(place, &told)?;
    Ok(answer)
}

fn device_name(thread: &'static Thread, file: u32, code: Code, place: u32) -> Answer {
    let from: DeviceName32 = guest::read(place)?;
    let mut name = DeviceName64 { length: from.length as u64, name: from.name as u64 };
    let answer = pass(thread, file, code, &mut name)?;
    guest::write(place, &DeviceName32 { length: name.length as u32, ..from })?;
    Ok(answer)
}

fn graphics_client(thread: &'static Thread, file: u32, code: Code, place: u32) -> Answer {
    let from: GraphicsClient32 = guest::read(place)?;
    let mut client = GraphicsClient64 { index: from.index, ..GraphicsClient64::zero() };
    let answer = pass(thread, file, code, &mut client)?;
    let told = GraphicsClient32 {
        index: client.index,
        is_known: client.is_known,
        numbers: client.numbers.map(|it| it as u32),
    };
    guest::write(place, &told)?;
    Ok(answer)
}

fn next_picture(thread: &'static Thread, file: u32, code: Code, place: u32) -> Answer {
    let from: NextPicture32 = guest::read(place)?;
    let mut picture = NextPicture64 {
        kind: from.kind,
        sequence: from.sequence,
        // What a program passes here is a value of its own, which comes back with the event.
        seconds_or_signal: from.seconds_or_signal as u32 as i64,
        microseconds: 0,
    };
    let answer = pass(thread, file, code, &mut picture)?;
    let told = NextPicture32 {
        kind: picture.kind,
        sequence: picture.sequence,
        seconds_or_signal: picture.seconds_or_signal as i32,
        microseconds: picture.microseconds as i32,
    };
    guest::write(place, &told)?;
    Ok(answer)
}

/// Whether the file's driver is Intel's older one, as the driver itself says.
fn is_intel(file: u32) -> bool {
    let mut name = [0u8; 8];
    let mut version = DriverVersion64::zero();
    version.name_length = name.len() as u64;
    version.name = crate::border::kernel::Arg::from(&mut name).address();
    let asked = code::<DriverVersion64>(BOTH, b'd', 0);
    own!(n::IOCTL, file, asked.0, &mut version).is_ok()
        && version.name_length == 4
        && name.starts_with(b"i915")
}

/// Intel asks for a value with this code. Under another driver the code is another request, of the same
/// form for both.
fn intel_parameter(thread: &'static Thread, file: u32, code: Code, place: u32) -> Answer {
    if !is_intel(file) {
        return same(thread, file, code, place);
    }
    let from: IntelParameter32 = guest::read(place)?;
    let mut parameter = IntelParameter64 { which: from.which, gap: 0, value: from.value as u64 };
    pass(thread, file, code, &mut parameter)
}

fn screen_buffer(thread: &'static Thread, file: u32, code: Code, place: u32) -> Answer {
    let from: ScreenBuffer32 = guest::read(place)?;
    let modifiers = from.modifiers.map(|it| it.get());
    let mut buffer = ScreenBuffer64 { id: from.id, rest: from.rest, gap: 0, modifiers };
    let answer = pass(thread, file, code, &mut buffer)?;
    guest::write(place, &buffer.id)?;
    Ok(answer)
}

// --- Controllers ------------------------------------------------------------------------------------------------

fn long_shake(from: &Shake32) -> Shake64 {
    Shake64 { head: from.head, gap: 0, shape: from.shape, custom: from.custom as u64 }
}

fn short_shake(from: &Shake64) -> Shake32 {
    Shake32 { head: from.head, gap: 0, shape: from.shape, custom: from.custom as u32 }
}

fn shake(thread: &'static Thread, file: u32, code: Code, place: u32) -> Answer {
    let mut effect = long_shake(&guest::read(place)?);
    let answer = pass(thread, file, code, &mut effect)?;
    // It got a number.
    guest::write(place, &short_shake(&effect))?;
    Ok(answer)
}

fn long_shake_asked(from: &ShakeAsked32) -> ShakeAsked64 {
    ShakeAsked64 {
        request: from.request,
        answer: from.answer,
        effect: long_shake(&from.effect),
        before: long_shake(&from.before),
    }
}

fn begin_shake_asked(thread: &'static Thread, file: u32, code: Code, place: u32) -> Answer {
    let mut asked = long_shake_asked(&guest::read(place)?);
    let answer = pass(thread, file, code, &mut asked)?;
    let told = ShakeAsked32 {
        request: asked.request,
        answer: asked.answer,
        effect: short_shake(&asked.effect),
        before: short_shake(&asked.before),
    };
    guest::write(place, &told)?;
    Ok(answer)
}

fn end_shake_asked(thread: &'static Thread, file: u32, code: Code, place: u32) -> Answer {
    pass(thread, file, code, &mut long_shake_asked(&guest::read(place)?))
}

const EVENT32: u32 = size_of::<InputEvent32>() as u32;
const EVENT64: u32 = size_of::<InputEvent64>() as u32;

#[derive(Clone, Copy, PartialEq, Eq)]
enum EventFile {
    /// A controller or keyboard.
    Device,
    /// The file of a program that plays one.
    Played,
}

/// A device's two numbers.
fn numbers_of(device: u64) -> (u64, u64) {
    (device >> 8 & 0xfff, device & 0xff | device >> 12 & !0xff)
}

/// Whether the file's events have the time in front: 24 bytes for the kernel, 16 for the program. The file
/// tells that, never what is read or written. It is asked before the request, so that a request waits at
/// the same file that was asked.
fn events_of(file: u32) -> Option<EventFile> {
    const INPUT: u64 = 13;
    const PLAYED: (u64, u64) = (10, 223);
    const FROM_HERE: u32 = 1;
    // These devices have no place to go on from. Most files have one, and need no second question.
    if own!(n::LSEEK, file, 0u32, FROM_HERE) != Err(ESPIPE) {
        return None;
    }
    let stat = stat_of(file)?;
    let (major, minor) = numbers_of(stat.special_device);
    if stat.mode & KIND != CHARACTERS {
        return None;
    }
    if (major, minor) == PLAYED {
        return Some(EventFile::Played);
    }
    // Under the same major lie controllers in the older form, which tell no time.
    let mut version = 0u32;
    let version_code = code::<u32>(WRITES, b'E', 1);
    (major == INPUT && own!(n::IOCTL, file, version_code.0, &mut version).is_ok())
        .then_some(EventFile::Device)
}

/// Whether `read` and `write` translate what goes through this file.
pub fn holds_events(file: u32) -> bool {
    events_of(file).is_some()
}

/// How many events go to or come from the kernel at once.
const AT_ONCE: usize = 128;

pub fn read(thread: &'static Thread, [file, into, count, ..]: Args) -> Answer {
    if count < EVENT32 || events_of(file).is_none() {
        return ask!(thread, n::READ, file, into, count);
    }
    // Into our own memory: the program's is touched only as far as the answer says. Fewer than were asked
    // for is an answer the device may give too.
    let mut events = [InputEvent64::zero(); AT_ONCE];
    let wanted = ((count / EVENT32) as usize).min(AT_ONCE) as u32;
    let length = ask!(thread, n::READ, file, &mut events, wanted * EVENT64)?;
    let got = (length as u32 / EVENT64) as usize;
    for (i, event) in events[..got].iter().enumerate() {
        guest::write_at(into, i, &short_event(event))?;
    }
    Ok((got as u32 * EVENT32) as i64)
}

fn short_event(event: &InputEvent64) -> InputEvent32 {
    InputEvent32 {
        seconds: event.seconds as i32,
        microseconds: event.microseconds as i32,
        what: event.what,
        value: event.value,
    }
}

fn long_event(event: &InputEvent32) -> InputEvent64 {
    InputEvent64 {
        seconds: event.seconds as i64,
        microseconds: event.microseconds as i64,
        what: event.what,
        value: event.value,
    }
}

/// Until it is made, a played device takes its description by `write`, which is the same in both sizes.
fn is_made(file: u32) -> bool {
    const NAME_OF_THE_DEVICE: u32 = 0x8000_552c;
    own!(n::IOCTL, file, NAME_OF_THE_DEVICE, 0u32) != Err(ENOENT)
}

pub fn write(thread: &'static Thread, [file, from, count, ..]: Args) -> Answer {
    // A controller takes no more than this in one request.
    const MOST_TAKEN: u32 = 4096;
    let kind = if count < EVENT32 { None } else { events_of(file) };
    let count = match kind {
        Some(EventFile::Device) => count.min(MOST_TAKEN),
        Some(EventFile::Played) if is_made(file) => count,
        _ => return ask!(thread, n::WRITE, file, from, count),
    };
    let whole = (count / EVENT32) as usize;
    let mut done = 0;
    while done < whole {
        let mut events = [InputEvent64::zero(); AT_ONCE];
        let mut ready = 0;
        while ready < AT_ONCE.min(whole - done) {
            let Ok(event) = guest::read_at::<InputEvent32>(from, done + ready) else { break };
            events[ready] = long_event(&event);
            ready += 1;
        }
        // The kernel takes those before an address that is not there, and answers only that.
        if ready > 0 {
            if let Err(error) = ask!(thread, n::WRITE, file, &events, ready * size_of::<InputEvent64>()) {
                return if done == 0 { Err(error) } else { Ok(done as i64 * EVENT32 as i64) };
            }
            done += ready;
        }
        if ready < AT_ONCE && done < whole {
            return Err(EFAULT);
        }
    }
    Ok(done as i64 * EVENT32 as i64)
}

/// The sets of bits that a controller tells: the kernel gives a 32-bit program whole numbers of 32 bits,
/// and a 64-bit one of 64. So the room is cut to what the first form holds.
fn bits_length(number: u8) -> Option<usize> {
    // The highest bit of each set, as the kernel has it: properties, keys, lights, sounds, switches, and
    // then what an axis, a key and so on can do, by the kind of event.
    let highest: u32 = match number {
        0x09 => 0x1f,
        0x18 => 0x2ff,
        0x19 => 0x0f,
        0x1a => 0x07,
        0x1b => 0x11,
        0x20 => 0x1f,
        0x21 => 0x2ff,
        0x22 => 0x0f,
        0x23 => 0x3f,
        0x24 => 0x07,
        0x25 => 0x11,
        0x31 => 0x0f,
        0x32 => 0x07,
        0x35 => 0x7f,
        _ => return None,
    };
    // The kernel counts so many bits as the highest number says, not one more.
    Some(highest.div_ceil(32) as usize * 4)
}

fn cut_to_bits(file: u32, code: Code) -> Code {
    match bits_length(code.number()) {
        Some(length)
            if code.letter() == b'E'
                && code.direction() == WRITES
                && code.size() > length
                && events_of(file) == Some(EventFile::Device) =>
        {
            code.with_size(length)
        }
        _ => code,
    }
}

// --- Networks ------------------------------------------------------------------------------------------------------

/// When the last message came.
fn time_of_message(thread: &'static Thread, file: u32, code: Code, place: u32) -> Answer {
    const IN_MICROSECONDS: u32 = 0x8906;
    if code.0 == IN_MICROSECONDS {
        let mut time = Timeval64::zero();
        ask!(thread, n::IOCTL, file, code.0, &mut time)?;
        guest::write(place, &short_timeval(&time))?;
    } else {
        let mut time = Timespec64::zero();
        ask!(thread, n::IOCTL, file, code.0, &mut time)?;
        Form::Short.write(place, &time)?;
    }
    Ok(0)
}

fn long_interface(from: &Interface32) -> Interface64 {
    let pair = |low: u32, high: u32| low as u64 | (high as u64) << 32;
    let [a, b, c, d] = from.value;
    Interface64 { name: from.name, value: [pair(a, b), pair(c, d), 0] }
}

fn interface(thread: &'static Thread, file: u32, code: Code, place: u32) -> Answer {
    let mut it = long_interface(&guest::read(place)?);
    let answer = ask!(thread, n::IOCTL, file, code.0, &mut it)?;
    let [ab, cd, _] = it.value;
    let value = [ab as u32, (ab >> 32) as u32, cd as u32, (cd >> 32) as u32];
    guest::write(place, &Interface32 { name: it.name, value })?;
    Ok(answer)
}

/// The value is the address of a structure, which is the same in both sizes.
fn interface_with_data(thread: &'static Thread, file: u32, code: Code, place: u32) -> Answer {
    let from: Interface32 = guest::read(place)?;
    let it = Interface64 { name: from.name, value: [from.value[0] as u64, 0, 0] };
    ask!(thread, n::IOCTL, file, code.0, &it)
}

fn interfaces(thread: &'static Thread, file: u32, code: Code, place: u32) -> Answer {
    const FEW: usize = 64;
    const SIZE32: i32 = size_of::<Interface32>() as i32;
    const SIZE64: i32 = size_of::<Interface64>() as i32;
    /// How many 64-bit numbers one of the kernel's entries has.
    const NUMBERS: usize = size_of::<Interface64>() / 8;
    let from: InterfaceList32 = guest::read(place)?;
    // Without a place for them it only asks how much room they need.
    let mut list = InterfaceList64 { length: 0, gap: 0, entries: 0 };
    let mut few = [0u64; FEW * NUMBERS];
    let mut many = None;
    let mut entries: &mut [u64] = &mut few;
    if from.entries != 0 {
        if from.length < 0 {
            return Err(EINVAL);
        }
        // Room for as many as there are now, not for as many as the program says it has.
        own!(n::IOCTL, file, code.0, &mut list)?;
        let count = (from.length / SIZE32).min(list.length / SIZE64) as usize;
        if count > FEW {
            entries = many.insert(Scratch::new(count * NUMBERS)?).numbers();
        }
        list.length = count as i32 * SIZE64;
        list.entries = crate::border::kernel::Arg::from(entries.first_mut()).address();
    }
    let answer = ask!(thread, n::IOCTL, file, code.0, &mut list)?;
    let count = list.length / SIZE64;
    if from.entries != 0 {
        for (i, entry) in entries.chunks_exact(NUMBERS).take(count as usize).enumerate() {
            let &[first, second, ab, cd, _] = entry else { break };
            let mut name = [0u8; 16];
            name[..8].copy_from_slice(&first.to_ne_bytes());
            name[8..].copy_from_slice(&second.to_ne_bytes());
            let value = [ab as u32, (ab >> 32) as u32, cd as u32, (cd >> 32) as u32];
            guest::write_at(from.entries, i, &Interface32 { name, value })?;
        }
    }
    guest::write(place, &InterfaceList32 { length: count * SIZE32, ..from })?;
    Ok(answer)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn is_passed_on(code: u32) -> bool {
        find(Code(code)).is_some()
    }

    #[test]
    fn codes_are_the_kernels() {
        // As the kernel's 32-bit code has them written out.
        assert_eq!(TRANSLATED[0].0, Code(0x8004_6601));
        assert_eq!(TRANSLATED[1].0, Code(0x4004_6602));
        assert_eq!(code::<DriverVersion32>(BOTH, b'd', 0), Code(0xc024_6400));
        assert_eq!(code::<IntelParameter32>(BOTH, b'd', 0x46), Code(0xc008_6446));
        assert_eq!(code::<Shake32>(READS, b'E', 0x80), Code(0x402c_4580));
    }

    #[test]
    fn a_letter_that_two_devices_use_is_told_apart() {
        // Terminals, but not network tunnels or sound's timers.
        assert!(is_passed_on(0x5401) && is_passed_on(0x5413) && is_passed_on(0x8004_5430));
        assert!(!is_passed_on(0x4004_54ca) && !is_passed_on(0x8004_5400));
        // Playing a controller, but not raw USB or sound's mixer.
        assert!(is_passed_on(0x5501) && is_passed_on(0x4004_5564));
        assert!(!is_passed_on(0xc010_5500) && !is_passed_on(0x802c_550a) && !is_passed_on(0x8004_5500));
        // Wine's ways to wait, but not a disk's.
        assert!(is_passed_on(0x4028_4e82) || is_passed_on(0xc028_4e82));
        assert!(!is_passed_on(0x4e40));
    }

    #[test]
    fn a_device_number_has_more_than_eight_bits_on_each_side() {
        // /dev/uinput, and another device of the same kind whose second number ends in the same bits.
        assert_eq!(numbers_of(0x0adf), (10, 223));
        assert_eq!(numbers_of(0x0010_0adf), (10, 479));
    }

    #[test]
    fn what_holds_long_numbers_is_refused() {
        // A serial port, sound, a camera, a disk's size.
        for code in [0x541e, 0x541f, 0xc25c_4111, 0xc044_5609, 0x1260, 0x8004_1272, 0x8b01] {
            assert!(!is_passed_on(code), "{code:#x}");
        }
    }
}
