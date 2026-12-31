// SPDX-License-Identifier: GPL-3.0-only
//! Linux kernel UAPI ABI definitions for the Apple Silicon SEP `machine-secret` keeper.
//!
//! Every ioctl number, struct layout, size assertion, and constant matches:
//! - `include/uapi/linux/apple-sep.h`
//! - `drivers/soc/apple/key.rs`

use core::mem::size_of;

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

const IOC_WRITE: u32 = 1;
const IOC_READ: u32 = 2;

pub const fn _ioc(dir: u32, ty: u32, nr: u32, size: usize) -> u32 {
    (dir << IOC_DIRSHIFT)
        | (ty << IOC_TYPESHIFT)
        | (nr << IOC_NRSHIFT)
        | ((size as u32) << IOC_SIZESHIFT)
}

pub const fn _ior<T>(ty: u32, nr: u32) -> u32 {
    _ioc(IOC_READ, ty, nr, size_of::<T>())
}

pub const fn _iowr<T>(ty: u32, nr: u32) -> u32 {
    _ioc(IOC_READ | IOC_WRITE, ty, nr, size_of::<T>())
}

// ============================================================================
// /dev/sep-key UAPI (SEP_KEY_GET_INFO, SEP_KEY_DERIVE, SEP_KEY_CLEAR)
// ============================================================================

pub const SEP_KEY_IOC_MAGIC: u32 = 0xB1;
pub const SEP_KEY_IFACE_VERSION: u32 = 4;

pub const SEP_KEY_FEATURE_DERIVE: u32 = 0x4000_0000;
pub const SEP_KEY_FEATURE_CLEAR: u32 = 0x8000_0000;

pub const SEP_KEY_DERIVE_SHARED_LEN: usize = 32;
pub const SEP_KEY_DERIVE_MACHINE_KEY: u32 = 0x1;

pub const SEP_KEY_CLEAR_ROTATE_KEYBAG: u32 = 0x1;
pub const SEP_KEY_CLEAR_ROTATE_REFKEY: u32 = 0x2;
pub const SEP_KEY_CLEAR_ALL: u32 = SEP_KEY_CLEAR_ROTATE_KEYBAG | SEP_KEY_CLEAR_ROTATE_REFKEY;

pub const SEP_KEY_HANDLE_MAX: usize = 2048;
pub const SEP_KEY_PUB_LEN: usize = 65;

// Handle framing constants (matching drivers/soc/apple/key.rs; test/mock only)
#[cfg(any(test, feature = "mock"))]
pub const SEP_KEY_HANDLE_MAGIC: [u8; 4] = *b"SEPK";
#[cfg(any(test, feature = "mock"))]
pub const SEP_KEY_HANDLE_VERSION_V1: u8 = 1;
#[cfg(any(test, feature = "mock"))]
pub const SEP_KEY_HANDLE_VERSION_USER: u8 = 2;
#[cfg(any(test, feature = "mock"))]
pub const SEP_KEY_HANDLE_FLAG_BIOMETRY: u8 = 0x01;

#[repr(C)]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct SepKeyInfo {
    pub version: u32,
    pub flags_supported: u32,
    pub handle_max: u32,
    pub features: u32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SepKeyDerive {
    pub flags: u32,
    pub handle_len: u32,
    pub peer_point: [u8; SEP_KEY_PUB_LEN],
    pub reserved: [u8; 3],
    pub shared: [u8; SEP_KEY_DERIVE_SHARED_LEN],
    pub handle: [u8; SEP_KEY_HANDLE_MAX],
}

impl Default for SepKeyDerive {
    fn default() -> Self {
        Self {
            flags: 0,
            handle_len: 0,
            peer_point: [0; SEP_KEY_PUB_LEN],
            reserved: [0; 3],
            shared: [0; SEP_KEY_DERIVE_SHARED_LEN],
            handle: [0; SEP_KEY_HANDLE_MAX],
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct SepKeyClear {
    pub flags: u32,
    pub generation: u32,
    pub reserved: [u32; 2],
}

pub const SEP_KEY_GET_INFO: u32 = _ior::<SepKeyInfo>(SEP_KEY_IOC_MAGIC, 0x20);
pub const SEP_KEY_DERIVE: u32 = _iowr::<SepKeyDerive>(SEP_KEY_IOC_MAGIC, 0x70);
pub const SEP_KEY_CLEAR: u32 = _iowr::<SepKeyClear>(SEP_KEY_IOC_MAGIC, 0x71);

// ============================================================================
// Compile-time ABI size assertions matching kernel `static_assert!` verbatim
// ============================================================================

const _: () = {
    assert!(size_of::<SepKeyInfo>() == 16);
    assert!(size_of::<SepKeyDerive>() == 2156);
    assert!(size_of::<SepKeyClear>() == 16);
};

#[cfg(test)]
mod tests {
    use super::*;
    use core::mem::offset_of;

    #[test]
    fn exact_ioctl_numbers_match_linux_uapi() {
        assert_eq!(SEP_KEY_GET_INFO, 0x8010_B120);
        assert_eq!(SEP_KEY_DERIVE, 0xC86C_B170);
        assert_eq!(SEP_KEY_CLEAR, 0xC010_B171);
        assert_eq!(SEP_KEY_FEATURE_DERIVE, 0x4000_0000);
        assert_eq!(SEP_KEY_FEATURE_CLEAR, 0x8000_0000);
    }

    #[test]
    fn critical_field_offsets_match_kernel_uapi() {
        assert_eq!(offset_of!(SepKeyDerive, peer_point), 8);
        assert_eq!(offset_of!(SepKeyDerive, shared), 76);
        assert_eq!(offset_of!(SepKeyDerive, handle), 108);
        assert_eq!(offset_of!(SepKeyClear, generation), 4);
    }
}
