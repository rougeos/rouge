// SPDX-License-Identifier: MIT
//! `rouge-biometrics-apple`: Zero-dependency Apple Silicon Touch ID D-Bus
//! service (`io.rouge.Biometrics`) speaking directly to Linux 7.4.0's
//! `/dev/sep-bio` v5 ioctl interface.

pub mod auth;
pub mod backend;
pub mod biometrics;
pub mod daemon;
pub mod dbus;
pub mod uapi;
