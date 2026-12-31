// SPDX-License-Identifier: GPL-3.0-only
//! `rouge-biometrics-apple`: Root-only Apple Silicon Touch ID Varlink service
//! (`com.rougeos.Biometrics`) backed directly by Linux 7.4.0's `/dev/sep-bio` v5
//! ioctl interface and `rouge-peer`.

pub mod backend;
pub mod lid;
pub mod protocol;
pub mod service;
pub mod uapi;
