//! rouge-memory, the memory guard (spec 32 section 2.2; task T1308). As
//! shipped it only watches and writes down when it would pause apps
//! (`watch`); started with `pause` it pauses them, and the desktop asks the
//! person what to end. It never ends anything by itself.

/// A line for the journal. The tests run too many turns for one.
macro_rules! note {
    ($($line:tt)*) => {
        if !cfg!(test) {
            rouge_peer::log!($($line)*)
        }
    };
}

pub mod cgroups;
pub mod guard;
pub mod helper;
pub mod journal;
pub mod manager;
pub mod names;
pub mod read;
pub mod reclaim;
pub mod rule;
pub mod server;
pub mod service;
pub mod session;
pub mod sys;
pub mod turn;
