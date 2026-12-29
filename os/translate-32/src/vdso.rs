//! The page that stands in for the one the kernel gives a 32-bit program (its "vDSO"): the way in for
//! requests, and the way back from handlers. It is a small shared library, because C libraries and
//! debuggers look into it as one.
use core::mem::offset_of;
use core::sync::atomic::{AtomicU32, Ordering};

use crate::border::processor::CODE_SEGMENT;
use crate::layouts::elf::{Dynamic32, FileHead32, FileSegment32, Symbol32};
use crate::plain_structures;

/// The kernel's 64-bit code segment.
const LONG_CODE_SEGMENT: u16 = 0x33;
const _: () = assert!(CODE_SEGMENT != LONG_CODE_SEGMENT);

/// Addresses in the page, for the crossings and for handlers' frames.
pub static START: AtomicU32 = AtomicU32::new(0);
pub static RETURN: AtomicU32 = AtomicU32::new(0);
pub static HANDLER_RETURN: AtomicU32 = AtomicU32::new(0);
pub static HANDLER_RETURN_WITH_INFO: AtomicU32 = AtomicU32::new(0);

plain_structures! {
    /// The 32-bit code. The three entries begin on a multiple of 16, each but the first after a `nop`, by
    /// which debuggers know a handler's return.
    struct Code {
        /// `ljmp $0x33, $target`
        enter: [u8; 1],
        target: [u8; 4],
        segment: [u8; 2],
        /// `ret`: where a request comes back.
        back: [u8; 1],
        gap: [u8; 8],
        /// `pop %eax; mov $119, %eax; int $0x80`
        handler_return: [u8; 8],
        gap_after: [u8; 8],
        /// `mov $173, %eax; int $0x80`
        handler_return_with_info: [u8; 7],
        gap_last: [u8; 9],
        /// 64-bit code: `jmp *entry(%rip)`
        long_jump: [u8; 6],
        /// The address lies on a multiple of 8: it is read while the program's flags still hold, and one
        /// of them has the processor refuse what is not aligned.
        gap_before_entry: [u8; 2],
        entry: [u8; 8],
    }

    /// A version of the names, and its own name.
    struct Version {
        revision: u16,
        flags: u16,
        index: u16,
        names: u16,
        hash: u32,
        name_at: u32,
        next: u32,
        name: u32,
        next_name: u32,
    }

    struct Image {
        head: FileHead32,
        segments: [FileSegment32; 2],
        /// One bucket, four symbols, the bucket, the chain.
        hash: [u32; 7],
        /// The later form: one bucket, the first symbol, one word that lets all through, the bucket, three
        /// hashes.
        later_hash: [u32; 9],
        symbols: [Symbol32; 4],
        versions: [u16; 4],
        version_list: [Version; 2],
        dynamic: [Dynamic32; DYNAMIC_ENTRIES],
        names: [u8; NAMES.len()],
        code: Code,
    }
}

const NOP: u8 = 0x90;

impl Code {
    fn new(page: u32, entry: u64) -> Code {
        let long_jump = page + (offset_of!(Image, code) + offset_of!(Code, long_jump)) as u32;
        Code {
            enter: [0xea],
            target: long_jump.to_le_bytes(),
            segment: LONG_CODE_SEGMENT.to_le_bytes(),
            back: [0xc3],
            gap: [NOP; 8],
            handler_return: [0x58, 0xb8, 119, 0, 0, 0, 0xcd, 0x80],
            gap_after: [NOP; 8],
            handler_return_with_info: [0xb8, 173, 0, 0, 0, 0xcd, 0x80],
            gap_last: [NOP; 9],
            long_jump: [0xff, 0x25, 2, 0, 0, 0],
            gap_before_entry: [NOP; 2],
            entry: entry.to_le_bytes(),
        }
    }
}

/// Filled up with zeros so that the code after it begins on a multiple of 16.
const NAMES: [u8; 100] = {
    let given = b"\0linux-gate.so.1\0LINUX_2.5\0__kernel_vsyscall\0__kernel_sigreturn\0__kernel_rt_sigreturn";
    let mut names = [0; 100];
    let mut i = 0;
    while i < given.len() {
        names[i] = given[i];
        i += 1;
    }
    names
};
const LIBRARY_NAME: u32 = 1;
const VERSION_NAME: u32 = 17;
const ENTRIES: [(u32, usize, usize); 3] = [
    (27, offset_of!(Code, enter), 8),
    (45, offset_of!(Code, handler_return), 8),
    (64, offset_of!(Code, handler_return_with_info), 7),
];

const DYNAMIC_ENTRIES: usize = 11;

const _: () = assert!(size_of::<Image>() <= 4096 && offset_of!(Image, code) % 16 == 0);

/// The end of a name in the list, for its hash.
fn name(at: u32) -> &'static [u8] {
    let rest = &NAMES[at as usize..];
    &rest[..rest.iter().position(|&byte| byte == 0).unwrap_or(0)]
}

fn later_hash(name: &[u8]) -> u32 {
    name.iter().fold(5381u32, |hash, &byte| hash.wrapping_mul(33).wrapping_add(byte as u32))
}

fn old_hash(name: &[u8]) -> u32 {
    name.iter().fold(0u32, |hash, &byte| {
        let hash = (hash << 4).wrapping_add(byte as u32);
        let top = hash & 0xf000_0000;
        (hash ^ top >> 24) & !top
    })
}

/// The page, for this place, with this entry of the translator's.
pub fn image(page: u32, entry: u64) -> Image {
    const LOAD: u32 = 1;
    const DYNAMIC: u32 = 2;
    const CODE_AT: usize = offset_of!(Image, code);
    let segment = |kind, start: usize, size: usize, flags| FileSegment32 {
        kind,
        in_file: start as u32,
        address: start as u32,
        unused: start as u32,
        file_size: size as u32,
        memory_size: size as u32,
        flags,
        alignment: if kind == LOAD { 4096 } else { 4 },
    };
    let mut head: FileHead32 = crate::border::plain::from_bytes(b"\x7fELF\x01\x01\x01");
    head.kind = 3;
    head.machine = 3;
    head.version = 1;
    head.entry = CODE_AT as u32;
    head.segments_at = offset_of!(Image, segments) as u32;
    head.head_size = size_of::<FileHead32>() as u16;
    head.segment_size = size_of::<FileSegment32>() as u16;
    head.segment_count = 2;

    const NOTHING: Symbol32 = Symbol32 { name: 0, value: 0, size: 0, info: 0, other: 0, section: 0 };
    const GLOBAL_FUNCTION: u8 = 1 << 4 | 2;
    let mut symbols = [NOTHING; 4];
    let mut hashes = [0; 3];
    for (i, (name_at, at, size)) in ENTRIES.into_iter().enumerate() {
        symbols[i + 1] = Symbol32 {
            name: name_at,
            value: (CODE_AT + at) as u32,
            size: size as u32,
            info: GLOBAL_FUNCTION,
            other: 0,
            section: 1,
        };
        // The lowest bit marks the last.
        hashes[i] = later_hash(name(name_at)) & !1 | (i == 2) as u32;
    }

    const VERSION_SIZE: u32 = size_of::<Version>() as u32;
    let version = |index: u16, name_at: u32, is_first: bool| Version {
        revision: 1,
        flags: is_first as u16,
        index,
        names: 1,
        hash: old_hash(name(name_at)),
        name_at: offset_of!(Version, name) as u32,
        next: if is_first { VERSION_SIZE } else { 0 },
        name: name_at,
        next_name: 0,
    };

    let mut dynamic = [Dynamic32 { tag: 0, value: 0 }; DYNAMIC_ENTRIES];
    let entries = [
        (14, LIBRARY_NAME as usize),
        (4, offset_of!(Image, hash)),
        (0x6fff_fef5, offset_of!(Image, later_hash)),
        (5, offset_of!(Image, names)),
        (6, offset_of!(Image, symbols)),
        (10, NAMES.len()),
        (11, size_of::<Symbol32>()),
        (0x6fff_fff0, offset_of!(Image, versions)),
        (0x6fff_fffc, offset_of!(Image, version_list)),
        (0x6fff_fffd, 2),
    ];
    for (to, (tag, value)) in dynamic.iter_mut().zip(entries) {
        *to = Dynamic32 { tag, value: value as u32 };
    }

    Image {
        head,
        segments: [
            segment(LOAD, 0, size_of::<Image>(), 5),
            segment(DYNAMIC, offset_of!(Image, dynamic), size_of::<[Dynamic32; DYNAMIC_ENTRIES]>(), 4),
        ],
        hash: [1, 4, 1, 0, 2, 3, 0],
        later_hash: [1, 1, 1, 0, u32::MAX, 1, hashes[0], hashes[1], hashes[2]],
        symbols,
        versions: [0, 2, 2, 2],
        version_list: [version(1, LIBRARY_NAME, true), version(2, VERSION_NAME, false)],
        dynamic,
        names: NAMES,
        code: Code::new(page, entry),
    }
}

/// The page is in place here now.
pub fn placed_at(page: u32) {
    let code = |at: usize| page + (offset_of!(Image, code) + at) as u32;
    START.store(code(offset_of!(Code, enter)), Ordering::Relaxed);
    RETURN.store(code(offset_of!(Code, back)), Ordering::Relaxed);
    HANDLER_RETURN.store(code(offset_of!(Code, handler_return)), Ordering::Relaxed);
    HANDLER_RETURN_WITH_INFO.store(code(offset_of!(Code, handler_return_with_info)), Ordering::Relaxed);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_names_stand_where_they_are_said_to() {
        assert_eq!(name(LIBRARY_NAME), b"linux-gate.so.1");
        assert_eq!(name(VERSION_NAME), b"LINUX_2.5");
        let names = ENTRIES.map(|entry| name(entry.0));
        assert_eq!(names, [&b"__kernel_vsyscall"[..], b"__kernel_sigreturn", b"__kernel_rt_sigreturn"]);
    }

    #[test]
    fn each_entry_but_the_first_begins_after_a_nop() {
        for (_, at, _) in ENTRIES {
            assert_eq!(at % 16, 0);
        }
        let code = Code::new(0x1000, 0);
        assert_eq!((code.gap[7], code.gap_after[7]), (NOP, NOP));
    }
}
