// SPDX-License-Identifier: GPL-3.0-only
//! `rouge-power` — Unprivileged per-user power and brightness session service
//! for Rouge (`com.rougeos.Power` over Varlink).

#![forbid(unsafe_code)]

#[macro_use(log)]
extern crate rouge_peer;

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
