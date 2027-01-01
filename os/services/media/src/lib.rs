//! rouge-media: the system's decoder of H.264, H.265 and AAC (T2628, D479).
//! One process serves one stream. README.md has the order of things and what
//! can reach what.
#![deny(unsafe_code)]

mod ffmpeg;
mod open;
mod session;
mod shares;
/// For main and the tests.
#[doc(hidden)]
pub mod shut;
mod sys;

pub use session::serve;
pub use shares::{Shares, OPENINGS, SOUND_STREAMS, VIDEO_STREAMS};
/// For the tests, which write the same text.
#[doc(hidden)]
pub use open::base64;
