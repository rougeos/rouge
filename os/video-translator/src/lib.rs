//! A VA-API driver for video decoders that speak the kernel's stateless interface (README.md).
//!
//! A player loads this library through libva. What it sends comes from a film that nobody vouches
//! for, and this code runs inside the player: every fault ends as an error that the player sees,
//! never as a crash or a wait without end.
#![deny(unsafe_code)]

// So that fuzz/start, which the fuzz targets share, also finds this library in its own tests.
#[cfg(test)]
extern crate self as video_translator;

pub mod bits;
#[allow(unsafe_code)]
pub mod border;
pub mod decoder;
pub mod driver;
pub mod formats;
pub mod places;
pub mod queue;
pub mod recording;
pub mod say;
