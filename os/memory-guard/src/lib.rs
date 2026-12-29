//! rouge-memory, the memory guard (spec 32 section 2.2; task T1308). As
//! shipped it only watches and writes down when it would pause apps
//! (`watch`); started with `pause` it pauses them, and the desktop asks the
//! person what to end. By itself it ends one thing only: a system app of ours
//! without a window, asked to end before a pause (D225, point 3).

/// A line for the journal. The tests run too many turns for one.
macro_rules! note {
    ($($line:tt)*) => {
        if !cfg!(test) {
            rouge_peer::log!($($line)*)
        }
    };
}

pub mod apps;
pub mod cgroups;
pub mod guard;
pub mod journal;
pub mod names;
pub mod procs;
pub mod read;
pub mod reclaim;
pub mod rule;
pub mod server;
pub mod service;
pub mod session;
pub mod sys;
pub mod turn;
