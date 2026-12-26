//! What this folder's services share (README.md): how they read from the session's bus and send to it.
#![cfg_attr(test, allow(clippy::arithmetic_side_effects, clippy::expect_used, clippy::indexing_slicing))]

pub mod bus;
