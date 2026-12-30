//! The line between the framework and a web engine in a program of its own: the messages
//! ([`message`]), what a picture must be before it is touched ([`Picture`]), what may be said when
//! ([`Ledger`]), and what carries them ([`Line`]: a socket on Linux, ports on macOS). No engine is named here,
//! and both sides use the same code.
//!
//! **Each side takes the other's messages as hostile.** The engine runs the web's code, so what it
//! sends is read as if a hostile page had written it. Whatever breaks a rule below ends the line,
//! and with it the engine, never the app: a page says that it stopped, and can be loaded again.
//!
//! - A message is at most [`MESSAGE_BYTES`] long and carries at most [`HANDLES`] descriptors, and
//!   exactly as many as it says it does.
//! - What comes with a message is a picture's: memory, a graphics card's, or a surface of the system's. It is
//!   judged as it comes. Anything else ends the line, and is closed on a thread that nobody waits for
//!   (`closing`): behind it may be a file system of the engine's own, which never answers.
//! - Every text, number and list in it has a limit, checked as it is read ([`message::read`]).
//! - The app holds at most [`WAITING`] messages for an engine that does not read, of [`WAITING_BYTES`]
//!   together, and the engine what its pages may have to say ([`Message::WAITING`](message::Message)).
//!   The one after that ends the line.
//! - **No page gets so far by itself.** The engine's side stops each page earlier (`serve::Served::say`),
//!   or one page would take all the others along.
//! - What was not asked for is not taken: a page nobody opened, an answer to no question, a picture
//!   more than the framework has given back room for ([`Ledger`]).
//! - What a side does not know it ignores: a message by its name, a field by its name. A new *value*
//!   of a known field is sent only to a side that said in its hello that it can take it.
//! - Nothing a page wrote is in an [`End`], so none of it reaches a log.

#[cfg(any(target_os = "linux", target_os = "macos"))]
mod channel;
#[cfg(any(target_os = "linux", target_os = "macos"))]
pub(crate) mod closing;
mod ledger;
pub mod message;
mod picture;
#[cfg(target_os = "macos")]
mod ports;
#[cfg(target_os = "macos")]
mod shared;
#[cfg(target_os = "linux")]
mod socket;

#[cfg(any(target_os = "linux", target_os = "macos"))]
pub use channel::{Line, Put};
pub use ledger::{LENT, Ledger, PAGES, PROFILES, Verdict};
#[cfg(target_os = "linux")]
pub use picture::Opened;
#[cfg(any(target_os = "linux", target_os = "macos"))]
pub use picture::Room;
pub use picture::{Picture, Pixels, Plane, UNSEEN, within};
#[cfg(target_os = "macos")]
pub use ports::{Handle, Way};
#[cfg(target_os = "macos")]
pub use shared::{Surface, Surface as Arrived};
#[cfg(target_os = "linux")]
pub use socket::{Arrived, Handle, Way, pair};

/// The interface's number. A new message or field is not a new number; taking one away or
/// changing what it means is.
pub const NUMBER: u32 = 1;
pub const MESSAGE_BYTES: usize = 64 * 1024;
pub const HANDLES: usize = 4;
pub const WAITING: usize = 4096;
pub const WAITING_BYTES: usize = 8 * 1024 * 1024;

/// Why a line ended.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum End {
    /// The other side closed it, or is gone.
    Closed,
    /// The other side speaks another number.
    OtherNumber(u32),
    /// The rule that was broken, in words of ours.
    Broken(&'static str),
}
