// SPDX-License-Identifier: GPL-3.0-only
//! `rouge-audio-dsp` — Stage 1 signal-path speaker protection library (`T600`).

/// `eprintln!` that drops a line it cannot write: whoever reads our log can be gone before us, and
/// `eprintln!` panics then, which ends the program where it stands (task T1988).
#[macro_export]
macro_rules! log {
    ($($line:tt)*) => {{
        use ::std::io::Write as _;
        let _ = ::std::writeln!(::std::io::stderr(), $($line)*);
    }};
}

pub(crate) mod alsa;
pub mod dsp;
pub mod engine;
pub mod json;
pub mod limiter;
pub mod profiles;
pub mod protection;
pub mod thermal_sense;

#[cfg(all(
    target_os = "linux",
    target_env = "gnu",
    target_endian = "little",
    target_pointer_width = "64",
    any(target_arch = "x86_64", target_arch = "aarch64")
))]
pub mod pcm_linux;

pub use alsa::find_alsa_card_in;
