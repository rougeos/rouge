//! Every structure in src/layouts, held against the kernel's own description of it by a C compiler: how
//! large it is, and where each field lies and how large that is.
mod kernel;

use std::collections::BTreeSet;
use std::fmt::Write;
use std::io::Write as _;
use std::process::{Command, Stdio};

use translate_32::border::plain::{Described, Layout};
use translate_32::layouts;

/// Where the kernel describes, for itself, what a 32-bit program passes. The computer's own file comes
/// before the one for all computers, which leaves out what that has.
const FOR_32_BIT: &[&str] = &[
    "arch/x86/include/asm/compat.h",
    "include/asm-generic/compat.h",
    "include/linux/compat.h",
    "include/vdso/time32.h",
    "include/linux/time32.h",
    "arch/x86/include/asm/ia32.h",
];

/// What the kernel's own files take for granted.
const BEFORE: &str = "
#include <linux/types.h>
#include <linux/time_types.h>
#include <asm/sigcontext.h>
#include <asm/siginfo.h>
typedef __u8 u8; typedef __u16 u16; typedef __u32 u32; typedef __u64 u64;
typedef __s8 s8; typedef __s16 s16; typedef __s32 s32; typedef __s64 s64;
#define __user
#define __packed __attribute__((packed))
#define __ARCH_HAS_SA_RESTORER
#define CONFIG_IA32_EMULATION
#define _COMPAT_NSIG 64
#define _COMPAT_NSIG_WORDS (_COMPAT_NSIG / _COMPAT_NSIG_BPW)
#define _COMPAT_NSIG_BPW 32
";

/// The text from `start` to the `}` that ends it, and the rest of that line.
fn block(text: &str, start: usize) -> &str {
    let mut depth = 0;
    for (i, letter) in text[start..].char_indices() {
        match letter {
            '{' => depth += 1,
            '}' if depth == 1 => {
                let end = text[start + i..].find('\n').unwrap();
                return &text[start..start + i + end];
            }
            '}' => depth -= 1,
            _ => {}
        }
    }
    panic!("no end: {}", &text[start..start + 100]);
}

/// The kernel's text that says what a name stands for.
fn definition(name: &str, text: &str) -> Option<String> {
    if let Some(start) = text.find(&format!("\nstruct {name} {{")) {
        return Some(block(text, start + 1).to_owned());
    }
    if let Some(end) = text.find(&format!("}} {name};")) {
        let start = text[..end].rfind("\ntypedef ").unwrap();
        return Some(block(text, start + 1).to_owned());
    }
    let is_it = |line: &&str| {
        line.starts_with("typedef ")
            && line.trim_end_matches(';').split_whitespace().next_back() == Some(name)
    };
    text.lines().find(is_it).map(str::to_owned)
}

/// The same, with all that it stands on before it.
fn with_all_before(name: &str, files: &[String], seen: &mut BTreeSet<String>, into: &mut String) {
    if !seen.insert(name.to_owned()) {
        return;
    }
    let Some(text) = files.iter().find_map(|file| definition(name, file)) else {
        return;
    };
    let words = text.split(|letter: char| !letter.is_alphanumeric() && letter != '_');
    for word in words.filter(|word| {
        ["compat_", "__compat_", "old_"].iter().any(|it| word.starts_with(it)) || word.ends_with("_ia32")
    }) {
        with_all_before(word, files, seen, into);
    }
    writeln!(into, "{text}").unwrap();
}

/// A C file that compiles only when the layout is right.
fn check(layout: &Layout) -> String {
    let mut text = String::from("#include <stddef.h>\n");
    match layout.described {
        Described::Header(headers) => {
            for header in ["linux/types.h"].into_iter().chain(headers.split(' ')) {
                writeln!(text, "#include <{header}>").unwrap();
            }
        }
        Described::Source(file) => {
            text.push_str(BEFORE);
            let files: Vec<String> = [file].iter().chain(FOR_32_BIT).map(|file| kernel::read(file)).collect();
            let name = layout.c.strip_prefix("struct ").unwrap_or(layout.c);
            let before = text.len();
            with_all_before(name, &files, &mut BTreeSet::new(), &mut text);
            assert!(text.len() > before, "{} is not in {file}", layout.c);
        }
    }
    let c = layout.c;
    writeln!(text, "_Static_assert(sizeof({c}) == {}, \"size of {c}\");", layout.size).unwrap();
    for &(fields, offset, size) in layout.fields.iter().filter(|(fields, _, _)| !fields.is_empty()) {
        // One field here may be several there, each beginning where the one before it ends.
        let mut end = offset.to_string();
        for field in fields.split(' ') {
            let name = field.trim_end_matches("..");
            writeln!(text, "_Static_assert(offsetof({c}, {name}) == {end}, \"place of {name}\");").unwrap();
            end = format!("offsetof({c}, {name}) + sizeof((({c} *)0)->{name})");
        }
        if !fields.ends_with("..") {
            writeln!(text, "_Static_assert({end} == {}, \"end of {fields}\");", offset + size).unwrap();
        }
    }
    text
}

fn compile(text: &str, bits: u8) -> Result<(), String> {
    let compiler = std::env::var("CC").unwrap_or("gcc".into());
    let mut words = compiler.split_whitespace();
    let mut child = Command::new(words.next().unwrap())
        .args(words)
        .args([&format!("-m{bits}"), "-nostdinc", "-fsyntax-only", "-w", "-x", "c", "-"])
        .arg("-isystem")
        .arg(kernel::headers())
        .arg("-isystem")
        .arg(concat!(env!("CARGO_MANIFEST_DIR"), "/tests/kernel"))
        .stdin(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap_or_else(|error| panic!("{compiler}: {error}"));
    child.stdin.take().unwrap().write_all(text.as_bytes()).unwrap();
    let output = child.wait_with_output().unwrap();
    if output.status.success() {
        return Ok(());
    }
    Err(String::from_utf8_lossy(&output.stderr).into_owned())
}

#[test]
#[ignore = "needs the kernel's source (tests/kernel/mod.rs)"]
fn every_layout_is_the_kernels() {
    let mut wrong = Vec::new();
    let mut count = 0;
    for layout in layouts::ALL.iter().copied().flatten() {
        count += 1;
        if let Err(error) = compile(&check(layout), layout.bits) {
            let lines: Vec<&str> = error.lines().filter(|line| line.contains("error")).take(6).collect();
            wrong.push(format!(
                "{} ({}, {} bits):\n  {}",
                layout.rust,
                layout.c,
                layout.bits,
                lines.join("\n  ")
            ));
        }
    }
    println!("{count} layouts");
    assert!(count > 90, "the tables were not found");
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}

/// The check itself must be able to fail.
#[test]
#[ignore = "needs the kernel's source (tests/kernel/mod.rs)"]
fn a_wrong_layout_is_found() {
    let right = translate_32::layouts::files::LAYOUTS[0];
    let (name, offset, size) = right.fields[1];
    let fields: &'static [_] = Box::leak(Box::new([(name, offset + 4, size)]));
    let moved = Layout { fields, ..right };
    let grown = Layout { size: right.size + 8, ..right };
    assert!(compile(&check(&right), right.bits).is_ok());
    assert!(compile(&check(&moved), right.bits).unwrap_err().contains("place of"));
    assert!(compile(&check(&grown), right.bits).unwrap_err().contains("size of"));
    let grown: &'static [_] = Box::leak(Box::new([(name, offset, size + 1)]));
    assert!(compile(&check(&Layout { fields: grown, ..right }), right.bits).unwrap_err().contains("end of"));
}
