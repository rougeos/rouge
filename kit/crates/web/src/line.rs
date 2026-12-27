//! The line between the framework and a web engine in a program of its own: the messages
//! ([`message`]), what a picture must be before it is touched ([`Picture`]), what may be said when
//! ([`Ledger`]), and the socket that carries them (`Line`, Linux so far). No engine is named here,
//! and both sides use the same code.
//!
//! **Each side takes the other's messages as hostile.** The engine runs the web's code, so what it
//! sends is read as if a hostile page had written it. Whatever breaks a rule below ends the line,
//! and with it the engine, never the app: a page says that it stopped, and can be loaded again.
//!
//! - A message is at most [`MESSAGE_BYTES`] long and carries at most [`HANDLES`] descriptors, and
//!   exactly as many as it says it does.
//! - A descriptor is memory's or a graphics card's. Any other ends the line, and nothing here waits for the
//!   file system behind it: that may be one of the engine's own, which never answers.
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

#[cfg(target_os = "linux")]
mod channel;
mod ledger;
pub mod message;
mod picture;

#[cfg(target_os = "linux")]
pub use channel::{Line, pair};
pub use ledger::{LENT, Ledger, PAGES, Verdict};
#[cfg(target_os = "linux")]
pub use picture::{Opened, Room};
pub use picture::{Picture, Pixels, Plane};
#[cfg(target_os = "linux")]
pub(crate) use picture::{PIXELS, SIDE};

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
