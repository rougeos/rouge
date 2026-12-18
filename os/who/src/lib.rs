//! rouge-who: "who is this?" and "who holds this?" for the system (spec 32
//! section 1, decisions D88 and D173).
//!
//! - `rule`: the cgroup-to-subject rule, a pure function.
//! - `subject`: the shapes on the wire (Subject, Holder).
//! - `client`: what the system's own parts link to ask the service.
//! - the rest is the service: `identify`, `walk`, `diag`, `names`, `server`.

pub mod client;
pub mod diag;
pub mod identify;
pub mod names;
pub mod rule;
pub mod server;
pub mod subject;
pub mod sys;
pub mod walk;
#[cfg(test)]
mod testenv;
