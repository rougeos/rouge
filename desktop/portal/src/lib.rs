//! What this folder's services share (README.md): how they read from the session's bus and send to it
//! (`bus.rs`), what names an app (`app.rs`), how they read and write files that others can reach
//! (`files.rs`), and the sign of life they give the service manager (`alive.rs`).
#![cfg_attr(test, allow(clippy::arithmetic_side_effects, clippy::expect_used, clippy::indexing_slicing, clippy::panic))]

pub mod alive;
pub mod app;
pub mod appearance;
pub mod bus;
pub mod files;
mod kde;
