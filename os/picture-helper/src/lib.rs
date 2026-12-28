//! What the helper and its decoders share. The helper (main.rs) uses `request`, `kind`, `sandbox`
//! and `answer`; the decoders use the rest, inside the sandbox. Nothing here links a library that
//! reads pictures: only the decoder that needs one does.

/// `eprintln!` that drops a line it cannot write: whoever reads our log can be gone before us, and
/// `eprintln!` panics then, which ends the program where it stands (task T1988).
#[macro_export]
macro_rules! log {
    ($($line:tt)*) => {{
        use ::std::io::Write as _;
        let _ = ::std::writeln!(::std::io::stderr(), $($line)*);
    }};
}

pub mod answer;
pub mod calls;
pub mod confine;
pub mod inside;
pub mod kind;
pub mod processors;
pub mod request;
pub mod resample;
pub mod sandbox;
pub mod size;
