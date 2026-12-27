// SPDX-License-Identifier: MIT
//! `rouge-audio-dsp` — Stage 1 signal-path speaker protection library (`T600`).

pub(crate) mod alsa;
pub mod dsp;
pub mod engine;
pub mod json;
pub mod limiter;
pub mod profiles;

#[cfg(all(
    target_os = "linux",
    target_env = "gnu",
    target_endian = "little",
    target_pointer_width = "64",
    any(target_arch = "x86_64", target_arch = "aarch64")
))]
pub mod pcm_linux;

pub use alsa::find_alsa_card_in;
