//! The list of requests (src/requests/rows.rs) and of numbers (src/numbers.rs), held against the kernel's
//! own lists.
mod kernel;

use std::collections::{BTreeMap, BTreeSet};

use translate_32::requests::rows::ROWS;
use translate_32::requests::How;

/// Requests with a function of their own for 32-bit programs that does the same as the other: each was read.
const SAME_ALTHOUGH: &[(u16, &str)] = &[
    (176, "a set of signals has the same bytes in both sizes"),
    (179, "a set of signals has the same bytes in both sizes"),
    (321, "a set of signals has the same bytes in both sizes"),
    (327, "a set of signals has the same bytes in both sizes"),
    (342, "differs only in that a 32-bit program must say that it can hold large files"),
    (371, "differs only in a flag that the kernel sets for itself"),
];

#[test]
#[ignore = "needs the kernel's source (tests/kernel/mod.rs)"]
fn no_request_is_left_out() {
    let rows: BTreeMap<u16, _> = ROWS.iter().map(|row| (row.number, row)).collect();
    assert_eq!(rows.len(), ROWS.len(), "a number is there twice");
    let mut known = 0;
    for request in kernel::requests_of_32_bit().iter().filter(|it| it.function.is_some()) {
        let row = rows.get(&request.number);
        let row = row.unwrap_or_else(|| panic!("no row for {} ({})", request.number, request.name));
        assert_eq!(row.name, request.name, "number {}", request.number);
        known += 1;
    }
    assert_eq!(known, ROWS.len(), "rows for requests that the kernel does not know");
    println!("{known} requests");
}

/// What is passed on as it is must be the same function of the kernel, and it must not have another for
/// 32-bit programs.
#[test]
#[ignore = "needs the kernel's source (tests/kernel/mod.rs)"]
fn the_same_is_the_same() {
    let functions: BTreeMap<u16, String> =
        kernel::requests_of_64_bit().into_iter().filter_map(|it| Some((it.number, it.function?))).collect();
    let of_32_bit: BTreeMap<u16, _> =
        kernel::requests_of_32_bit().into_iter().map(|it| (it.number, it)).collect();
    let mut count = 0;
    for row in ROWS {
        let How::Same(number) = row.how else { continue };
        let request = &of_32_bit[&row.number];
        assert_eq!(request.function.as_ref(), functions.get(&number), "{} ({})", row.number, row.name);
        let is_read = SAME_ALTHOUGH.iter().any(|(number, _)| *number == row.number);
        assert_eq!(request.for_32_bit.is_some(), is_read, "{} ({})", row.number, row.name);
        count += 1;
    }
    println!("{count} passed on as they are");
}

/// The numbers written by hand, `pub const NAME: u16 = NUMBER;` a line.
#[test]
#[ignore = "needs the kernel's source (tests/kernel/mod.rs)"]
fn the_numbers_are_the_kernels() {
    let numbers: BTreeMap<String, u16> =
        kernel::requests_of_64_bit().into_iter().map(|it| (it.name.to_uppercase(), it.number)).collect();
    let mut count = 0;
    for line in include_str!("../src/numbers.rs").lines().filter_map(|line| line.strip_prefix("pub const ")) {
        let (name, number) = line.trim_end_matches(';').split_once(": u16 = ").unwrap();
        assert_eq!(numbers.get(name), Some(&number.parse().unwrap()), "{name}");
        count += 1;
    }
    assert!(count > 300);
}

/// The kernel answers some requests of one number and one function differently when a 32-bit program asks.
/// Each such place was read, and tests/asks-who-calls.txt says what becomes of it.
#[test]
#[ignore = "needs the kernel's source (tests/kernel/mod.rs)"]
fn every_place_that_asks_who_calls_was_read() {
    const QUESTIONS: &[&str] =
        &["in_compat_syscall", "in_ia32_syscall", "in_32bit_syscall", "is_compat_task"];
    const FOLDERS: &[&str] = &[
        "arch/x86", "block", "crypto", "drivers", "fs", "include", "init", "io_uring", "ipc", "kernel",
        "lib", "mm", "net", "security", "sound", "virt",
    ];
    let read: BTreeSet<&str> = include_str!("asks-who-calls.txt")
        .lines()
        .filter(|line| !line.starts_with('#'))
        .map(|line| line.split_once("  ").unwrap().0)
        .collect();
    let files = FOLDERS.iter().flat_map(|folder| kernel::files(folder));
    let asks = |file: &String| QUESTIONS.iter().any(|question| kernel::read(file).contains(question));
    let there: BTreeSet<String> = files.filter(asks).collect();
    let there: BTreeSet<&str> = there.iter().map(String::as_str).collect();
    let new: Vec<_> = there.difference(&read).collect();
    let gone: Vec<_> = read.difference(&there).collect();
    assert!(new.is_empty() && gone.is_empty(), "new: {new:#?}, gone: {gone:#?}");
}
