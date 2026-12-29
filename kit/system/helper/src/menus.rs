//! The menus that other programs have on the bus (`com.canonical.dbusmenu`), read for the desktop: those of the window
//! in front (`rouge-menus`, ../../menus) and that of an app's icon. Whoever reads one has made sure of whose it is.
//!
//! - reader.rs: one menu, read and followed for as long as its [`Menu`] is kept.
//! - menu.rs: what an app says of it, within limits and cleaned.
mod menu;
mod reader;

use std::time::Duration;

pub(crate) use menu::{REPLY, unfilled};
pub use reader::{Address, App, Ask, Begins, Menu, Task, Tell};

/// How long an app has to answer, and the bus.
pub const ANSWER: Duration = Duration::from_secs(1);
/// What did not work is tried again after each of these. A reading then no more, unless the app says something.
pub const PAUSES: [Duration; 4] = [Duration::from_secs(1), Duration::from_secs(2), Duration::from_secs(4), Duration::from_secs(8)];
