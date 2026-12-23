// SPDX-License-Identifier: MIT
//! Linux 7.4.0 kernel UAPI ABI definitions for `/dev/sep-bio` (version 5) and
//! `/dev/sep-bio-rearm`.
//!
//! Every ioctl number, struct layout, size assertion, field offset, and
//! constant matches the kernel UAPI ABI byte-for-byte.

use core::mem::{offset_of, size_of};
use core::sync::atomic::{compiler_fence, Ordering};

// ============================================================================
// Secure byte zeroization
// ============================================================================

/// Overwrites `buf` with zeroes using volatile writes and a compiler fence so
/// the compiler cannot elide clearing sensitive buffers before drop.
pub fn zeroize(buf: &mut [u8]) {
    for b in buf.iter_mut() {
        // SAFETY: `b` is a valid, aligned mutable reference to a `u8`.
        unsafe { core::ptr::write_volatile(b, 0) };
    }
    compiler_fence(Ordering::SeqCst);
}

// ============================================================================
// Linux asm-generic/ioctl.h encoding (aarch64 / generic Linux)
// ============================================================================

const IOC_NRBITS: u32 = 8;
const IOC_TYPEBITS: u32 = 8;
const IOC_SIZEBITS: u32 = 14;

const IOC_NRSHIFT: u32 = 0;
const IOC_TYPESHIFT: u32 = IOC_NRSHIFT + IOC_NRBITS;
const IOC_SIZESHIFT: u32 = IOC_TYPESHIFT + IOC_TYPEBITS;
const IOC_DIRSHIFT: u32 = IOC_SIZESHIFT + IOC_SIZEBITS;

const IOC_NONE: u32 = 0;
const IOC_WRITE: u32 = 1;
const IOC_READ: u32 = 2;

pub const fn _ioc(dir: u32, ty: u32, nr: u32, size: usize) -> u32 {
    (dir << IOC_DIRSHIFT)
        | (ty << IOC_TYPESHIFT)
        | (nr << IOC_NRSHIFT)
        | ((size as u32) << IOC_SIZESHIFT)
}

pub const fn _io(ty: u32, nr: u32) -> u32 {
    _ioc(IOC_NONE, ty, nr, 0)
}

pub const fn _ior<T>(ty: u32, nr: u32) -> u32 {
    _ioc(IOC_READ, ty, nr, size_of::<T>())
}

pub const fn _iow<T>(ty: u32, nr: u32) -> u32 {
    _ioc(IOC_WRITE, ty, nr, size_of::<T>())
}

pub const fn _iowr<T>(ty: u32, nr: u32) -> u32 {
    _ioc(IOC_READ | IOC_WRITE, ty, nr, size_of::<T>())
}

// ============================================================================
// /dev/sep-bio & /dev/sep-bio-rearm UAPI constants (version 5)
// ============================================================================

pub const MAGIC: u32 = 0xB1;
pub const IFACE_VERSION: u32 = 5;

pub const DEVICE_PATH: &str = "/dev/sep-bio";
pub const REARM_DEVICE_PATH: &str = "/dev/sep-bio-rearm";

pub const UUID_LEN: usize = 16;
pub const LABEL_LEN: usize = 128;
pub const NONCE_LEN: usize = 32;
pub const TOKEN_LEN: usize = 32;
pub const MAX_IDENTITIES: usize = 32;
pub const SEP_USER_CAPACITY: usize = 3;
pub const ENROL_MAX_CAPTURES: u32 = 36;

pub const ATTEST_CHALLENGE_LEN: usize = 32;
pub const ATTEST_PUB_LEN: usize = 65;
pub const ATTEST_SIG_MAX: usize = 72;
pub const REARM_SECRET_MAX: usize = 1024;

// Poll states.
pub const STATE_IDLE: u32 = 0;
pub const STATE_PENDING: u32 = 1;
pub const STATE_PROGRESS: u32 = 2;
pub const STATE_DONE: u32 = 3;
pub const STATE_FAILED: u32 = 4;

// Guidance codes.
pub const GUIDANCE_NONE: u32 = 0;
pub const GUIDANCE_PLACE: u32 = 1;
pub const GUIDANCE_LIFT_AND_MOVE: u32 = 2;
pub const GUIDANCE_HOLD_STILL: u32 = 3;
pub const GUIDANCE_LIFT: u32 = 4;
pub const GUIDANCE_CENTER: u32 = 5;
pub const GUIDANCE_TOO_FAST: u32 = 6;
pub const GUIDANCE_CLEAN: u32 = 7;

// Verify match results.
pub const MATCH_NO_MATCH: u32 = 0;
pub const MATCH_MATCH: u32 = 1;
pub const MATCH_NOT_COMPARED: u32 = 2;

// Operation status codes.
pub const STATUS_LOCAL: u32 = 0;
pub const STATUS_SENSOR: u32 = 1;
pub const STATUS_ENCLAVE: u32 = 2;
pub const STATUS_TOO_MANY: u32 = 3;
pub const STATUS_TIMEOUT: u32 = 4;
pub const STATUS_RETRY: u32 = 5;
pub const STATUS_UNFILED: u32 = 6;
pub const STATUS_REJECTED: u32 = 7;
pub const STATUS_LOCKOUT: u32 = 8;

// Info capability flags (`Info.reserved[0]`).
pub const INFO_LIVE_COUNT_VALID: u32 = 1;
pub const INFO_VERIFY_ACCOUNT: u32 = 2;

// VerifyStart flags.
pub const VERIFY_ACCOUNT: u32 = 1;

// Lockout flags.
pub const LOCKOUT_FLAG_EVERY_PASSWORD: u32 = 1;
pub const LOCKOUT_FLAG_AFTER_BOOT: u32 = 2;
pub const LOCKOUT_FLAG_FAILED_ATTEMPTS: u32 = 4;

// Rearm flags.
pub const REARM_FLAG_BOOT_WAIT_ONLY: u32 = 1;

/// Maps a kernel `Guidance` numeric code to a stable D-Bus string.
pub fn guidance_name(code: u32) -> &'static str {
    match code {
        GUIDANCE_NONE => "none",
        GUIDANCE_PLACE => "place",
        GUIDANCE_LIFT_AND_MOVE => "lift-and-move",
        GUIDANCE_HOLD_STILL => "hold-still",
        GUIDANCE_LIFT => "lift",
        GUIDANCE_CENTER => "center",
        GUIDANCE_TOO_FAST => "too-fast",
        GUIDANCE_CLEAN => "clean",
        _ => "none",
    }
}

// ============================================================================
// #[repr(C)] UAPI structs
// ============================================================================

#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Identity {
    pub uuid: [u8; UUID_LEN],
    pub label: [u8; LABEL_LEN],
}

impl Default for Identity {
    fn default() -> Self {
        Self {
            uuid: [0; UUID_LEN],
            label: [0; LABEL_LEN],
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Info {
    pub version: u32,
    pub sensor_present: u32,
    pub enrolled: u32,
    pub capacity: u32,
    pub enroll_stages: u32,
    pub reserved: [u32; 3],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct List {
    pub count: u32,
    pub reserved: u32,
    pub id: [Identity; MAX_IDENTITIES],
}

impl Default for List {
    fn default() -> Self {
        Self {
            count: 0,
            reserved: 0,
            id: [Identity::default(); MAX_IDENTITIES],
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct EnrolStart {
    pub flags: u32,
    pub account_uid: u32,
    pub finger: u32,
    pub reserved: u32,
    pub label: [u8; LABEL_LEN],
}

impl Default for EnrolStart {
    fn default() -> Self {
        Self {
            flags: 0,
            account_uid: 0,
            finger: 0,
            reserved: 0,
            label: [0; LABEL_LEN],
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct EnclaveList {
    pub count: u32,
    pub reserved: u32,
    pub uuid: [[u8; UUID_LEN]; MAX_IDENTITIES],
}

impl Default for EnclaveList {
    fn default() -> Self {
        Self {
            count: 0,
            reserved: 0,
            uuid: [[0; UUID_LEN]; MAX_IDENTITIES],
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct EnrolPoll {
    pub state: u32,
    pub stage: u32,
    pub stages_total: u32,
    pub status: u32,
    pub uuid: [u8; UUID_LEN],
    pub guidance: u32,
    pub progress_percent: u32,
}

#[repr(C)]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct VerifyStart {
    pub flags: u32,
    pub account_uid: u32,
    pub nonce: [u8; NONCE_LEN],
}

#[repr(C)]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct VerifyPoll {
    pub state: u32,
    pub result: u32,
    pub status: u32,
    pub guidance: u32,
    pub uuid: [u8; UUID_LEN],
    pub token: [u8; TOKEN_LEN],
    pub deadline_ns: u64,
}

#[repr(C)]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Delete {
    pub uuid: [u8; UUID_LEN],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Attest {
    pub sig_len: u32,
    pub challenge: [u8; ATTEST_CHALLENGE_LEN],
    pub public_key: [u8; ATTEST_PUB_LEN],
    pub signature: [u8; ATTEST_SIG_MAX],
    pub reserved: [u8; 3],
}

impl Default for Attest {
    fn default() -> Self {
        Self {
            sig_len: 0,
            challenge: [0; ATTEST_CHALLENGE_LEN],
            public_key: [0; ATTEST_PUB_LEN],
            signature: [0; ATTEST_SIG_MAX],
            reserved: [0; 3],
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Lockout {
    pub locked: u32,
    pub failures: u32,
    pub reserved: u32,
    pub flags: u32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Rearm {
    pub secret_len: u32,
    pub flags: u32,
    pub secret: [u8; REARM_SECRET_MAX],
}

impl Default for Rearm {
    fn default() -> Self {
        Self {
            secret_len: 0,
            flags: 0,
            secret: [0; REARM_SECRET_MAX],
        }
    }
}

// ============================================================================
// Wiping wrappers for sensitive UAPI request/response structs
// ============================================================================

/// Wipes `VerifyStart.nonce` when dropped.
pub struct WipingVerifyStart(pub VerifyStart);

impl Drop for WipingVerifyStart {
    fn drop(&mut self) {
        zeroize(&mut self.0.nonce);
    }
}

/// Wipes `VerifyPoll.token` and `VerifyPoll.uuid` when dropped.
pub struct WipingVerifyPoll(pub VerifyPoll);

impl Drop for WipingVerifyPoll {
    fn drop(&mut self) {
        zeroize(&mut self.0.token);
        zeroize(&mut self.0.uuid);
    }
}

/// Wipes `EnrolStart.label` when dropped.
pub struct WipingEnrolStart(pub EnrolStart);

impl Drop for WipingEnrolStart {
    fn drop(&mut self) {
        zeroize(&mut self.0.label);
    }
}

/// Wipes `Rearm.secret` when dropped.
pub struct WipingRearm(pub Box<Rearm>);

impl Drop for WipingRearm {
    fn drop(&mut self) {
        zeroize(&mut self.0.secret);
    }
}

// ============================================================================
// UAPI ioctl numbers
// ============================================================================

pub const IOC_GET_INFO: u32 = _ior::<Info>(MAGIC, 0x01);
pub const IOC_LIST: u32 = _ior::<List>(MAGIC, 0x02);
pub const IOC_ENROL_START: u32 = _iow::<EnrolStart>(MAGIC, 0x03);
pub const IOC_ENROL_POLL: u32 = _ior::<EnrolPoll>(MAGIC, 0x04);
pub const IOC_VERIFY_START: u32 = _iow::<VerifyStart>(MAGIC, 0x05);
pub const IOC_VERIFY_POLL: u32 = _ior::<VerifyPoll>(MAGIC, 0x06);
pub const IOC_CANCEL: u32 = _io(MAGIC, 0x07);
pub const IOC_DELETE: u32 = _iow::<Delete>(MAGIC, 0x08);
pub const IOC_DELETE_ALL: u32 = _io(MAGIC, 0x09);
pub const IOC_ATTEST: u32 = _iowr::<Attest>(MAGIC, 0x0a);
pub const IOC_LIST_ENCLAVE: u32 = _ior::<EnclaveList>(MAGIC, 0x0b);
pub const IOC_DELETE_ORPHAN: u32 = _iow::<Delete>(MAGIC, 0x0c);
pub const IOC_PREPARE_ENROL: u32 = _iow::<EnrolStart>(MAGIC, 0x0d);
pub const IOC_LOCKOUT_STATE: u32 = _ior::<Lockout>(MAGIC, 0x0e);
pub const IOC_REARM: u32 = _iow::<Rearm>(MAGIC, 0x0f);
pub const IOC_REQUIRE_PASSWORD: u32 = _io(MAGIC, 0x10);

// ============================================================================
// Compile-time ABI size and offset assertions
// ============================================================================

const _: () = {
    // Exact struct sizes baked into the ioctl numbers
    assert!(size_of::<Identity>() == 144);
    assert!(size_of::<Info>() == 32);
    assert!(size_of::<List>() == 4616);
    assert!(size_of::<EnrolStart>() == 144);
    assert!(size_of::<EnclaveList>() == 520);
    assert!(size_of::<EnrolPoll>() == 40);
    assert!(size_of::<VerifyStart>() == 40);
    assert!(size_of::<VerifyPoll>() == 72);
    assert!(size_of::<Delete>() == 16);
    assert!(size_of::<Attest>() == 176);
    assert!(size_of::<Lockout>() == 16);
    assert!(size_of::<Rearm>() == 1032);

    // Exact field offsets (verifies zero unexpected padding)
    assert!(offset_of!(Identity, uuid) == 0);
    assert!(offset_of!(Identity, label) == 16);

    assert!(offset_of!(Info, version) == 0);
    assert!(offset_of!(Info, sensor_present) == 4);
    assert!(offset_of!(Info, enrolled) == 8);
    assert!(offset_of!(Info, capacity) == 12);
    assert!(offset_of!(Info, enroll_stages) == 16);
    assert!(offset_of!(Info, reserved) == 20);

    assert!(offset_of!(List, count) == 0);
    assert!(offset_of!(List, reserved) == 4);
    assert!(offset_of!(List, id) == 8);

    assert!(offset_of!(EnrolStart, flags) == 0);
    assert!(offset_of!(EnrolStart, account_uid) == 4);
    assert!(offset_of!(EnrolStart, finger) == 8);
    assert!(offset_of!(EnrolStart, reserved) == 12);
    assert!(offset_of!(EnrolStart, label) == 16);

    assert!(offset_of!(EnclaveList, count) == 0);
    assert!(offset_of!(EnclaveList, reserved) == 4);
    assert!(offset_of!(EnclaveList, uuid) == 8);

    assert!(offset_of!(EnrolPoll, state) == 0);
    assert!(offset_of!(EnrolPoll, stage) == 4);
    assert!(offset_of!(EnrolPoll, stages_total) == 8);
    assert!(offset_of!(EnrolPoll, status) == 12);
    assert!(offset_of!(EnrolPoll, uuid) == 16);
    assert!(offset_of!(EnrolPoll, guidance) == 32);
    assert!(offset_of!(EnrolPoll, progress_percent) == 36);

    assert!(offset_of!(VerifyStart, flags) == 0);
    assert!(offset_of!(VerifyStart, account_uid) == 4);
    assert!(offset_of!(VerifyStart, nonce) == 8);

    assert!(offset_of!(VerifyPoll, state) == 0);
    assert!(offset_of!(VerifyPoll, result) == 4);
    assert!(offset_of!(VerifyPoll, status) == 8);
    assert!(offset_of!(VerifyPoll, guidance) == 12);
    assert!(offset_of!(VerifyPoll, uuid) == 16);
    assert!(offset_of!(VerifyPoll, token) == 32);
    assert!(offset_of!(VerifyPoll, deadline_ns) == 64);

    assert!(offset_of!(Delete, uuid) == 0);

    assert!(offset_of!(Attest, sig_len) == 0);
    assert!(offset_of!(Attest, challenge) == 4);
    assert!(offset_of!(Attest, public_key) == 36);
    assert!(offset_of!(Attest, signature) == 101);
    assert!(offset_of!(Attest, reserved) == 173);

    assert!(offset_of!(Lockout, locked) == 0);
    assert!(offset_of!(Lockout, failures) == 4);
    assert!(offset_of!(Lockout, reserved) == 8);
    assert!(offset_of!(Lockout, flags) == 12);

    assert!(offset_of!(Rearm, secret_len) == 0);
    assert!(offset_of!(Rearm, flags) == 4);
    assert!(offset_of!(Rearm, secret) == 8);

    // Exact ioctl numeric constants matching Linux asm-generic/ioctl.h
    assert!(IOC_GET_INFO == 0x8020_B101);
    assert!(IOC_LIST == 0x9208_B102);
    assert!(IOC_ENROL_START == 0x4090_B103);
    assert!(IOC_ENROL_POLL == 0x8028_B104);
    assert!(IOC_VERIFY_START == 0x4028_B105);
    assert!(IOC_VERIFY_POLL == 0x8048_B106);
    assert!(IOC_CANCEL == 0x0000_B107);
    assert!(IOC_DELETE == 0x4010_B108);
    assert!(IOC_DELETE_ALL == 0x0000_B109);
    assert!(IOC_ATTEST == 0xC0B0_B10A);
    assert!(IOC_LIST_ENCLAVE == 0x8208_B10B);
    assert!(IOC_DELETE_ORPHAN == 0x4010_B10C);
    assert!(IOC_PREPARE_ENROL == 0x4090_B10D);
    assert!(IOC_LOCKOUT_STATE == 0x8010_B10E);
    assert!(IOC_REARM == 0x4408_B10F);
    assert!(IOC_REQUIRE_PASSWORD == 0x0000_B110);
};

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ioctl_numbers_and_guidance_names_match_uapi() {
        assert_eq!(IOC_GET_INFO, 0x8020_B101);
        assert_eq!(IOC_LIST, 0x9208_B102);
        assert_eq!(IOC_ENROL_START, 0x4090_B103);
        assert_eq!(IOC_ENROL_POLL, 0x8028_B104);
        assert_eq!(IOC_VERIFY_START, 0x4028_B105);
        assert_eq!(IOC_VERIFY_POLL, 0x8048_B106);
        assert_eq!(IOC_CANCEL, 0x0000_B107);
        assert_eq!(IOC_DELETE, 0x4010_B108);
        assert_eq!(IOC_DELETE_ALL, 0x0000_B109);
        assert_eq!(IOC_ATTEST, 0xC0B0_B10A);
        assert_eq!(IOC_LIST_ENCLAVE, 0x8208_B10B);
        assert_eq!(IOC_DELETE_ORPHAN, 0x4010_B10C);
        assert_eq!(IOC_PREPARE_ENROL, 0x4090_B10D);
        assert_eq!(IOC_LOCKOUT_STATE, 0x8010_B10E);
        assert_eq!(IOC_REARM, 0x4408_B10F);
        assert_eq!(IOC_REQUIRE_PASSWORD, 0x0000_B110);

        assert_eq!(guidance_name(GUIDANCE_NONE), "none");
        assert_eq!(guidance_name(GUIDANCE_PLACE), "place");
        assert_eq!(guidance_name(GUIDANCE_LIFT_AND_MOVE), "lift-and-move");
        assert_eq!(guidance_name(GUIDANCE_HOLD_STILL), "hold-still");
        assert_eq!(guidance_name(GUIDANCE_LIFT), "lift");
        assert_eq!(guidance_name(GUIDANCE_CENTER), "center");
        assert_eq!(guidance_name(GUIDANCE_TOO_FAST), "too-fast");
        assert_eq!(guidance_name(GUIDANCE_CLEAN), "clean");
        assert_eq!(guidance_name(99), "none");
    }

    #[test]
    fn zeroize_clears_buffer() {
        let mut buf = [0xA5u8; 64];
        zeroize(&mut buf);
        assert!(buf.iter().all(|&b| b == 0));
    }
}
