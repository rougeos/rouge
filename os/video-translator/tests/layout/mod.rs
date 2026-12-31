//! Our copies of others' structures and numbers, held against their own headers by a C compiler.
//! The tests beside this folder write lines of C with it: tests/libva_layout.rs and
//! tests/kernel_layout.rs.
pub fn field_size<T, F>(_: fn(T) -> F) -> usize {
    std::mem::size_of::<F>()
}

/// Lines of C that compile only if each field lies where the header has it, with the same size.
/// Every field of ours must be named. One that stands for several of theirs has its first and last.
/// After a `;` come those that the C compiler leaves empty.
macro_rules! same {
    ($out:ident, $ours:ident $is:tt $theirs:literal:
        $($field:ident $first:literal $($last:literal)?,)* $(; $($gap:ident)*)?) => {
        let _ = |it: $ours| { let $ours { $($field: _,)* $($($gap: _,)*)? } = it; };
        let size = std::mem::size_of::<$ours>();
        writeln!($out, "_Static_assert(sizeof({0}) {1} {size}, \"{0}: size\");", $theirs, stringify!($is)).unwrap();
        $(
            let last = [$first $(, $last)?];
            let last = last[last.len() - 1];
            let start = std::mem::offset_of!($ours, $field);
            let end = start + $crate::layout::field_size(|it: $ours| it.$field);
            writeln!($out, "_Static_assert(offsetof({0}, {1}) == {start} && offsetof({0}, {last}) + \
                sizeof((({0} *)0)->{last}) == {end}, \"{0}: {1}\");", $theirs, $first).unwrap();
        )*
    };
}
pub(crate) use same;

/// Compiles the lines, with these folders searched before the system's.
pub fn check(name: &str, c: &str, folders: &[&str]) {
    let source = std::path::Path::new(env!("CARGO_TARGET_TMPDIR")).join(name);
    std::fs::write(&source, c).unwrap();
    let answer = std::process::Command::new("cc")
        .args(["-std=gnu11", "-Wall", "-Werror", "-Wno-unused", "-fsyntax-only"])
        .args(folders.iter().flat_map(|folder| ["-I", folder]))
        .arg(&source)
        .output()
        .expect("a C compiler");
    let said = String::from_utf8_lossy(&answer.stderr);
    assert!(answer.status.success(), "{said}");
    println!(
        "{} places and numbers are the same",
        c.matches("_Static_assert").count()
    );
}
