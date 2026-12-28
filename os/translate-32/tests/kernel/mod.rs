//! The kernel that the image has, as the tests are given it: `KERNEL_SOURCE` is its source, and
//! `KERNEL_HEADERS` the folder that `make headers_install ARCH=x86` filled. They are read, never copied
//! into this repository, whose licence is another.
#![allow(dead_code)]
use std::path::{Path, PathBuf};

fn folder(name: &str) -> PathBuf {
    let path = std::env::var_os(name).unwrap_or_else(|| panic!("{name} is not set (tests/kernel/mod.rs)"));
    let path = PathBuf::from(path);
    assert!(path.is_dir(), "{name} names no folder: {}", path.display());
    path
}

pub fn headers() -> PathBuf {
    folder("KERNEL_HEADERS")
}

pub fn read(file: &str) -> String {
    let path = folder("KERNEL_SOURCE").join(file);
    let bytes = std::fs::read(&path).unwrap_or_else(|error| panic!("{}: {error}", path.display()));
    String::from_utf8_lossy(&bytes).into_owned()
}

/// The C files under a folder, by their names from the kernel's root.
pub fn files(under: &str) -> Vec<String> {
    let root = folder("KERNEL_SOURCE");
    let mut folders = vec![root.join(under)];
    let mut found = Vec::new();
    while let Some(folder) = folders.pop() {
        for entry in std::fs::read_dir(folder).unwrap() {
            let entry = entry.unwrap();
            let path = entry.path();
            if entry.file_type().unwrap().is_dir() {
                folders.push(path);
            } else if path.extension().is_some_and(|it| it == "c" || it == "h") {
                found.push(path.strip_prefix::<&Path>(&root).unwrap().to_str().unwrap().to_owned());
            }
        }
    }
    found
}

/// A line of the kernel's lists of requests.
#[derive(Clone, Debug)]
pub struct Request {
    pub number: u16,
    pub name: String,
    /// Its function. A number that was given up has none.
    pub function: Option<String>,
    /// The function for 32-bit programs, where that is another.
    pub for_32_bit: Option<String>,
}

fn requests(file: &str, is_wanted: impl Fn(&str) -> bool) -> Vec<Request> {
    let text = read(file);
    let lines = text.lines().filter(|line| !line.starts_with('#') && !line.trim().is_empty());
    lines
        .map(|line| line.split_whitespace().collect::<Vec<_>>())
        .filter(|fields| is_wanted(fields[1]))
        .map(|fields| {
            let field = |index: usize| fields.get(index).filter(|it| **it != "-").map(|it| it.to_string());
            Request {
                number: fields[0].parse().unwrap(),
                name: fields[2].to_string(),
                function: field(3),
                for_32_bit: field(4),
            }
        })
        .collect()
}

pub fn requests_of_32_bit() -> Vec<Request> {
    requests("arch/x86/entry/syscalls/syscall_32.tbl", |_| true)
}

pub fn requests_of_64_bit() -> Vec<Request> {
    // The others are for a third kind of program, which our kernel does not run.
    requests("arch/x86/entry/syscalls/syscall_64.tbl", |kind| kind != "x32")
}
