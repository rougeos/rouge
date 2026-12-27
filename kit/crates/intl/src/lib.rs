//! Messages in the user's language, for Rust: a system service, a console program, and later the
//! framework's core (kit/docs/proposals/localization.md, stage 3; D95, D217). It is the twin of
//! `packages/intl`: the same message gives the same id and the same text from both, which the
//! cases in `tests/cases.json` hold, run by both. It needs nothing of the renderer or the core.
//!
//! A service says what happened as a [`Msg`]: the domain whose catalogs hold the message, and its
//! values. Only the id and the values go to another process.
//!
//! ```
//! use kit_intl::Msg;
//! let msg = Msg::english("accounts", "{$name} is signed out").with("name", "Ada");
//! assert_eq!(msg.in_english(), "Ada is signed out"); // for the journal: needs no file
//! assert_eq!(serde_json::to_string(&msg)?, r#"{"domain":"accounts","id":"tAGttTWJ","args":{"name":"Ada"}}"#);
//! # Ok::<(), serde_json::Error>(())
//! ```
//!
//! The program that shows it has the user's languages and the image's catalogs:
//!
//! ```no_run
//! # let received = "";
//! use kit_intl::{Msg, Texts};
//! let texts = Texts::new(["fr-CH", "en"], "/usr/share/kit/messages");
//! let msg: Msg = serde_json::from_str(received)?;
//! println!("{}", texts.text(&msg));
//! # Ok::<(), serde_json::Error>(())
//! ```

mod data;
mod format;
mod formats;
mod language;
mod message;
mod msg;
#[cfg(test)]
mod tests;
mod texts;

pub use data::FormatData;
pub use format::Part;
pub use formats::Clock;
pub use language::is_right_to_left;
pub use message::{message_id, Markup, Message, SyntaxError};
pub use msg::{Msg, Value};
pub use texts::Texts;
