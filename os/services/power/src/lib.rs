// SPDX-License-Identifier: MIT
//! `rouge-power` — Unprivileged per-user power and brightness session service
//! for Rouge (`com.rougeos.Power` over Varlink).

#![forbid(unsafe_code)]

/// `eprintln!` that drops a line it cannot write. Our stderr is read by the
/// compositor, which can be gone before us, and `eprintln!` panics then: a
/// crash and a core where the session had only ended.
#[macro_export]
macro_rules! log {
    ($($line:tt)*) => {{
        use std::io::Write as _;
        let _ = writeln!(std::io::stderr(), $($line)*);
    }};
}

pub mod engine;
pub mod logind;
pub mod policy;
pub mod profiles;
pub mod sensor;
pub mod service;
pub mod state;
pub mod sysfs;
pub mod varlink;
pub mod wayland;
