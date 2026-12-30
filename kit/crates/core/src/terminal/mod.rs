//! A terminal inside an app (kit/docs/terminal.md), without the engine underneath and without the
//! renderer.
//!
//! [`engine`] is what an engine is to us. The one engine here so far is [`stand_in`], a scripted
//! one: it is no terminal emulator.

pub mod engine;
pub mod stand_in;
