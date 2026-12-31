//! What this folder's services share (README.md): how much they keep of the session's bus (os/bus), what names
//! an app (`app.rs`), how they read and write files that others can reach (`files.rs`), how the system looks and
//! KDE's names for it (`appearance.rs`, `kde.rs`), how an app's words are made fit to be drawn (`text.rs`),
//! messages on a service's socket (`wire.rs`), and the sign of life they give the service manager (`alive.rs`).
#![cfg_attr(test, allow(clippy::arithmetic_side_effects, clippy::expect_used, clippy::indexing_slicing, clippy::panic))]

pub mod alive;
pub mod app;
pub mod appearance;
pub mod files;
mod kde;
pub mod text;
pub mod wire;

/// What the portal's programs keep of the bus. Files takes 512 KB, and asking it adds some words to an
/// app's own: less than this leaves for them. The document portal's answer names every document it
/// has, some 100 bytes each.
pub const LIMITS: rouge_bus::Limits = rouge_bus::Limits { answer: 8 * 1024 * 1024, other: 511 * 1024, queue: 64 };
