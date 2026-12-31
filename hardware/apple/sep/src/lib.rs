// SPDX-License-Identifier: GPL-3.0-only
//! `rouge-sep`: Apple Silicon SEP `machine-secret` keeper (`rouge-machine-secret-apple`).
//!
//! Modules:
//! - [`uapi`]: Linux kernel ioctl numbers and `#[repr(C)]` structs for `/dev/sep-key`
//! - [`crypto`]: Zero-dependency SHA-256, HMAC-SHA-256, HKDF-SHA-256, and RFC 9380 `P256_XMD:SHA-256_SSWU_RO_`
//! - [`transport`]: `SepTransport` and `LinuxSepTransport` (plus `MockSepTransport` under `test`/`mock`)
//! - [`machine_secret`]: `probe`, `derive`, `describe`, and `clear` keeper implementation

pub mod crypto;
pub mod machine_secret;
pub mod transport;
pub mod uapi;
