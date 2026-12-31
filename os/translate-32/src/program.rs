//! Puts a 32-bit program into memory as the kernel would, and starts it.
//!
//! The translator is started in one of two ways: by the kernel, which was told that 32-bit programs go
//! through it (`PATH NAME ARGUMENTS…`, with the open file beside them), or by its own name
//! (`rouge-translate-32 PATH ARGUMENTS…`).
#![forbid(unsafe_code)]
use core::ffi::CStr;

use crate::address_space::{AddressSpace, SPACE};
use crate::border::crossing;
use crate::border::guest;
use crate::border::plain::{bytes_of, Plain};
use crate::border::processor;
use crate::border::start::{arm, give_up, go, settle, Start, Texts};
use crate::border::thread::Thread;
use crate::elf::{self, Head, Plan, MOST_SEGMENTS, PAGE, SEGMENT_SIZE};
use crate::layouts::processes::Limit64;
use crate::numbers as n;
use crate::own;
use crate::process;
use crate::requests::files;
use crate::signals::{self, PROGRAM_ACTIONS};
use crate::vdso;

/// What the kernel tells a program at its start, by the kernel's numbers.
mod told {
    pub const OPEN_FILE: usize = 2;
    pub const SEGMENTS: u32 = 3;
    pub const SEGMENT_SIZE: u32 = 4;
    pub const SEGMENT_COUNT: u32 = 5;
    pub const PAGE_SIZE: u32 = 6;
    pub const LOADER: u32 = 7;
    pub const FLAGS: usize = 8;
    pub const ENTRY: u32 = 9;
    pub const USER: usize = 11;
    pub const EFFECTIVE_USER: usize = 12;
    pub const GROUP: usize = 13;
    pub const EFFECTIVE_GROUP: usize = 14;
    pub const PLATFORM: u32 = 15;
    pub const PROCESSOR: usize = 16;
    pub const TICKS: u32 = 17;
    pub const IS_SECURE: usize = 23;
    pub const CHANCE: u32 = 25;
    pub const PROCESSOR_MORE: usize = 26;
    pub const FILE_NAME: u32 = 31;
    pub const REQUESTS: u32 = 32;
    pub const KERNELS_PAGE: u32 = 33;
    pub const SMALLEST_SIGNAL_STACK: usize = 51;
}

const READ: u32 = 1;
const WRITE: u32 = 2;
const RUN: u32 = 4;
const PRIVATE: u32 = 2;
const FIXED: u32 = 0x10;
const ANONYMOUS: u32 = 0x20;
const RESERVES_NOTHING: u32 = 0x4000;
const FIXED_BUT_ONLY_IF_FREE: u32 = 0x10_0000;

pub fn run(start: Start) -> ! {
    const HAS_FSGSBASE: u64 = 2;
    if start.told(told::PROCESSOR_MORE).unwrap_or(0) & HAS_FSGSBASE == 0 {
        give_up("this processor or kernel lacks FSGSBASE");
    }
    processor::learn();
    let Ok(thread) = Thread::new(&PROGRAM_ACTIONS) else { give_up("no memory") };

    let Command { path, name, arguments } = command(&start);
    let mut chance = [0u32; 8];
    if own!(n::GETRANDOM, &mut chance, size_of_val(&chance), 0u32) != Ok(size_of_val(&chance) as i64) {
        give_up("no random numbers");
    }
    SPACE.take().begin(chance[0]);

    // The stack first, so that it lies on top, as programs expect it.
    let file = open_program(&start, path);
    files::remember_own_file(file);
    let (head, plan) = read_plan(file, path);
    let stack = make_stack(plan.stack, chance[1]);
    make_kernels_page();

    let program = load(file, &head, &plan, AddressSpace::program_place(chance[2]));
    settle(&start, path_of(file));
    if start.arguments.len() > 1 && start.told(told::OPEN_FILE).is_none() && !was_started_by_kernel(&start) {
        // The kernel names a process by its file; started by our own name it is the wrong one.
        const SET_NAME: u32 = 15;
        let mut short = [0u8; 16];
        for (to, from) in short[..15].iter_mut().zip(process::name()) {
            *to = *from;
        }
        let _ = own!(n::PRCTL, SET_NAME, &short);
    }
    SPACE.take().begin_break(program.end, chance[3]);
    let loader = plan.interpreter.map(|place| load_loader(file, place));
    let _ = own!(n::CLOSE, file);

    let facts = Facts {
        head: &head,
        program: &program,
        loader: loader.as_ref(),
        path,
        chance: [chance[4], chance[5], chance[6], chance[7]],
    };
    let esp = fill_stack(stack - chance[1] % 512 * 16, &start, name, arguments, &facts);
    let r = &thread.registers;
    r.esp.set(esp);
    r.eip.set(loader.map_or(program.entry, |loader| loader.entry));
    r.cs.set(processor::CODE_SEGMENT as u32);
    r.eflags.set(0x202);
    thread.go_back_whole.set(1);
    arm(thread);
    signals::begin(thread);
    go(thread)
}

struct Command {
    path: &'static CStr,
    /// What the program is told as its own name.
    name: &'static CStr,
    arguments: Texts,
}

/// The kernel was told to keep the name that the program was called by.
fn was_started_by_kernel(start: &Start) -> bool {
    const NAME_KEPT: u64 = 1;
    start.told(told::FLAGS).unwrap_or(0) & NAME_KEPT != 0
}

fn command(start: &Start) -> Command {
    let given = start.arguments;
    let Some(path) = given.get(1) else {
        give_up("which program? rouge-translate-32 PROGRAM [ARGUMENTS…]");
    };
    match given.get(2) {
        Some(name) if was_started_by_kernel(start) => Command { path, name, arguments: given.after(3) },
        _ => Command { path, name: path, arguments: given.after(2) },
    }
}

fn cannot(what: &str, path: &CStr) -> ! {
    const ERRORS: u32 = 2;
    let path = path.to_bytes();
    for part in [b"rouge-translate-32: ", path, b"\n"] {
        let _ = own!(n::WRITE, ERRORS, part, part.len());
    }
    give_up(what)
}

fn open_to_read(path: &CStr) -> u32 {
    const CLOSE_ON_EXEC: u32 = 0o2000000;
    match own!(n::OPEN, path, CLOSE_ON_EXEC, 0u32) {
        Ok(file) => file as u32,
        Err(_) => cannot("the file cannot be opened", path),
    }
}

/// The kernel hands the open file over: it may be one that the program's user can run but not read.
fn open_program(start: &Start, path: &CStr) -> u32 {
    match start.told(told::OPEN_FILE) {
        None => open_to_read(path),
        Some(file) => file as u32,
    }
}

fn read_at(file: u32, place: u32, into: &mut [u8]) -> usize {
    let length = into.len();
    own!(n::PREAD64, file, into, length, place).map_or(0, |count| count as usize)
}

fn read_plan(file: u32, path: &CStr) -> (Head, Plan) {
    let mut bytes = [0u8; elf::HEAD_SIZE];
    let mut list = [0u8; MOST_SEGMENTS * SEGMENT_SIZE];
    let read = || {
        let count = read_at(file, 0, &mut bytes);
        let head = elf::head(&bytes[..count])?;
        let count = read_at(file, head.segments_at, &mut list);
        Ok((head, elf::plan(&head, &list[..count])?))
    };
    match { read }() {
        Ok(both) => both,
        Err(elf::NotForUs) => cannot("this is not a 32-bit x86 program that can be run", path),
    }
}

/// Answers the end of it.
fn make_stack(kind: elf::Stack, chance: u32) -> u32 {
    const STACK_LIMIT: u32 = 3;
    const USUAL: u64 = 8 << 20;
    const LARGEST: u64 = 64 << 20;
    /// Kept free below it, so that a stack that grows too far ends the program instead of its data.
    const GAP: u32 = 1 << 20;
    let mut limit = Limit64::zero();
    let size = match own!(n::GETRLIMIT, STACK_LIMIT, &mut limit) {
        Ok(_) if limit.now <= LARGEST => limit.now.clamp(1 << 20, LARGEST).next_multiple_of(PAGE as u64),
        _ => USUAL,
    } as u32;
    let protection = if kind == elf::Stack::NoRun { READ | WRITE } else { READ | WRITE | RUN };
    if kind == elf::Stack::NotSaid {
        // An old program, whose file says nothing of what may run: whatever it may read may also run.
        const ASK: u32 = 0xffff_ffff;
        const READ_IMPLIES_RUN: u32 = 0x40_0000;
        let told =
            own!(n::PERSONALITY, ASK).and_then(|now| own!(n::PERSONALITY, now as u32 | READ_IMPLIES_RUN));
        if told.is_err() {
            SPACE.take().read_implies_run();
        }
    }
    let mut space = SPACE.take();
    let flags = PRIVATE | ANONYMOUS | RESERVES_NOTHING;
    let Ok(start) = space.map(0, size + GAP, 0, flags, -1, 0) else { give_up("no memory for the stack") };
    let start = start as u32 + GAP;
    if own!(n::MPROTECT, start, size, protection).is_err() {
        give_up("no memory for the stack");
    }
    space.lower_ceiling(start - GAP, chance >> 16);
    start + size
}

fn make_kernels_page() {
    let page = SPACE.take().map(0, PAGE, READ | WRITE, PRIVATE | ANONYMOUS, -1, 0);
    let Ok(page) = page else { give_up("no memory") };
    let page = page as u32;
    let image = vdso::image(page, crossing::from_program() as u64);
    if guest::write(page, &image).is_err() || own!(n::MPROTECT, page, PAGE, READ | RUN).is_err() {
        give_up("no memory");
    }
    vdso::placed_at(page);
}

/// A file in memory.
struct Loaded {
    /// How far it lies from where the file says.
    moved: u32,
    entry: u32,
    end: u32,
    /// Where the list of its parts lies, or 0.
    list_address: u32,
}

fn load(file: u32, head: &Head, plan: &Plan, wish: u32) -> Loaded {
    let size = plan.end - plan.start;
    let flags = PRIVATE | ANONYMOUS | RESERVES_NOTHING;
    let mut space = SPACE.take();
    let place = match head.has_fixed_place {
        true => space.map(plan.start, size, 0, flags | FIXED_BUT_ONLY_IF_FREE, -1, 0),
        false => space.map(wish, size, 0, flags, -1, 0),
    };
    let Ok(place) = place else { give_up("no room for the program in the lowest 4 GB") };
    let moved = (place as u32).wrapping_sub(plan.start);
    for part in plan.parts() {
        let protection = part.protection;
        if load_part(&space, file, part, moved, protection).is_none() {
            give_up("the program's file cannot be brought into memory");
        }
    }
    // The room was taken as one piece. What no part fills is given back: the kernel leaves it free, and
    // Wine's loader, whose parts lie far apart, puts things there.
    for (first, end) in plan.gaps() {
        let _ = space.unmap(first.wrapping_add(moved), end - first);
    }
    let list_address = if plan.list_address == 0 { 0 } else { plan.list_address.wrapping_add(moved) };
    Loaded { moved, entry: head.entry.wrapping_add(moved), end: plan.end.wrapping_add(moved), list_address }
}

fn load_part(space: &AddressSpace, file: u32, part: &elf::Part, moved: u32, protection: u32) -> Option<()> {
    let start = part.address.wrapping_add(moved);
    let file_end = start + part.file_size;
    let first_page = start & !(PAGE - 1);
    let mut empty_from = first_page;
    if part.file_size > 0 {
        let length = file_end - first_page;
        let from = part.in_file & !(PAGE - 1);
        space
            .map_here(first_page as u64, length, protection, PRIVATE | FIXED, file as i32, from as u64)
            .ok()?;
        empty_from = file_end.next_multiple_of(PAGE);
    }
    let end = start + part.memory_size;
    if part.memory_size > part.file_size {
        // The rest of the last page came from the file too. All of it is cleared, as the kernel does, and not
        // only what the program asks for: the C library's loader takes its first memory from behind its end.
        let zeros = [0u8; PAGE as usize];
        let rest = empty_from.saturating_sub(file_end);
        if part.file_size > 0 && protection & WRITE != 0 {
            guest::write_bytes(file_end, &zeros[..rest as usize]).ok()?;
        }
        if end > empty_from {
            let flags = PRIVATE | ANONYMOUS | FIXED;
            space.map_here(empty_from as u64, end - empty_from, protection, flags, -1, 0).ok()?;
        }
    }
    Some(())
}

/// The program that puts the libraries in place, as the program's file names it.
fn load_loader(file: u32, (place, length): (u32, u32)) -> Loaded {
    let mut name = [0u8; 512];
    let length = (length as usize).min(name.len() - 1);
    read_at(file, place, &mut name[..length]);
    let Ok(path) = CStr::from_bytes_until_nul(&name) else { give_up("the program's file is damaged") };
    let loader = open_to_read(path);
    let (head, plan) = read_plan(loader, path);
    let loaded = load(loader, &head, &plan, 0);
    let _ = own!(n::CLOSE, loader);
    loaded
}

/// The file's whole name, with a zero behind it.
fn path_of(file: u32) -> [u8; 4096] {
    let mut path = [0u8; 4096];
    process::path_of_open(file, &mut path[..4095]);
    path
}

struct Facts<'a> {
    head: &'a Head,
    program: &'a Loaded,
    loader: Option<&'a Loaded>,
    path: &'static CStr,
    chance: [u32; 4],
}

/// Writes one after the other into the program's stack.
struct Writer {
    at: u32,
}

impl Writer {
    fn put<T: Plain>(&mut self, value: &T) -> u32 {
        self.put_bytes(bytes_of(value))
    }

    /// Answers where they lie.
    fn put_bytes(&mut self, bytes: &[u8]) -> u32 {
        let at = self.at;
        if guest::write_bytes(at, bytes).is_err() {
            give_up("too many arguments");
        }
        self.at += bytes.len() as u32;
        at
    }
}

/// What a program finds on its stack: the count of its arguments, their addresses, those of its
/// environment, what the kernel tells it; and above them what the addresses point to.
fn fill_stack(end: u32, start: &Start, name: &'static CStr, arguments: Texts, facts: &Facts) -> u32 {
    const PLATFORM: &CStr = c"i686";
    let length = |text: &CStr| text.to_bytes_with_nul().len();
    let all = || core::iter::once(name).chain(arguments.iter());
    let texts = all().chain(start.environment.iter()).map(length).sum::<usize>()
        + length(facts.path)
        + length(PLATFORM)
        + size_of_val(&facts.chance);
    let Some(texts_at) = u32::try_from(texts).ok().and_then(|texts| end.checked_sub(texts)) else {
        give_up("too many arguments");
    };
    let mut texts = Writer { at: texts_at & !15 };
    let chance_at = texts.put(&facts.chance);
    let path_at = texts.put_bytes(facts.path.to_bytes_with_nul());
    let platform_at = texts.put_bytes(PLATFORM.to_bytes_with_nul());

    let as_given = |kind: usize| (kind as u32, start.told(kind).unwrap_or(0) as u32);
    let facts = [
        (told::REQUESTS, vdso::START.load(core::sync::atomic::Ordering::Relaxed)),
        (told::KERNELS_PAGE, vdso::START.load(core::sync::atomic::Ordering::Relaxed) & !(PAGE - 1)),
        as_given(told::SMALLEST_SIGNAL_STACK),
        as_given(told::PROCESSOR),
        (told::PAGE_SIZE, PAGE),
        (told::TICKS, 100),
        (told::SEGMENTS, facts.program.list_address),
        (told::SEGMENT_SIZE, SEGMENT_SIZE as u32),
        (told::SEGMENT_COUNT, facts.head.segment_count as u32),
        (told::LOADER, facts.loader.map_or(0, |loader| loader.moved)),
        (told::FLAGS as u32, 0),
        (told::ENTRY, facts.program.entry),
        as_given(told::USER),
        as_given(told::EFFECTIVE_USER),
        as_given(told::GROUP),
        as_given(told::EFFECTIVE_GROUP),
        as_given(told::IS_SECURE),
        (told::CHANCE, chance_at),
        as_given(told::PROCESSOR_MORE),
        (told::FILE_NAME, path_at),
        (told::PLATFORM, platform_at),
        (0, 0),
    ];
    let words = 1 + (1 + arguments.len() + 1) + (start.environment.len() + 1) + 2 * facts.len();
    let Some(esp) = (texts_at & !15).checked_sub(4 * words as u32) else { give_up("too many arguments") };
    let esp = esp & !15;
    let mut list = Writer { at: esp };
    list.put(&(1 + arguments.len() as u32));
    for text in all() {
        let at = texts.put_bytes(text.to_bytes_with_nul());
        list.put(&at);
    }
    list.put(&0u32);
    for text in start.environment.iter() {
        let at = texts.put_bytes(text.to_bytes_with_nul());
        list.put(&at);
    }
    list.put(&0u32);
    for (kind, value) in facts {
        list.put(&[kind, value]);
    }
    esp
}
