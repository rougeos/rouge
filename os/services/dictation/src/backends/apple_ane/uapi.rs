// SPDX-License-Identifier: GPL-3.0-only
//! Linux `DRM_IOCTL_ANE_*` ABI v1 userspace client (`drm/ane_accel.h`).
//!
//! Portable ABI definitions compile and unit-test on every target; actual
//! accel device ioctl and mmap execution is gated strictly to
//! `#[cfg(all(target_os = "linux", target_arch = "aarch64"))]`.

pub const DRM_IOCTL_BASE: u32 = b'd' as u32;
pub const DRM_COMMAND_BASE: u32 = 0x40;

pub const DRM_ANE_ABI_V1: u32 = 1;
pub const DRM_ANE_CHIP_H13: u32 = 13;
pub const DRM_ANE_CHIP_H14: u32 = 14;
pub const DRM_ANE_CHIP_H15: u32 = 15;
pub const DRM_ANE_CHIP_H16: u32 = 16;
pub const DRM_ANE_TILE_COUNT: usize = 0x20;
pub const DRM_ANE_FIFO_NID: u32 = 0x40;
pub const DRM_ANE_CMD_GRAN: usize = 0x10;

pub const DRM_CMD_VERSION: u32 = 0x00;
pub const DRM_ANE_CMD_GET_CAPS: u32 = DRM_COMMAND_BASE;
pub const DRM_ANE_CMD_BO_INIT: u32 = DRM_COMMAND_BASE + 0x01;
pub const DRM_ANE_CMD_BO_FREE: u32 = DRM_COMMAND_BASE + 0x02;
pub const DRM_ANE_CMD_SUBMIT: u32 = DRM_COMMAND_BASE + 0x03;

/// Standard driver-independent Linux `<drm/drm.h>` `struct drm_version` used to
/// verify the bound kernel driver name (`"ane"`) before issuing driver-private
/// `0x40+` ioctls.
#[repr(C)]
#[derive(Debug, Clone, Copy)]
pub struct DrmVersion {
    pub version_major: libc::c_int,
    pub version_minor: libc::c_int,
    pub version_patchlevel: libc::c_int,
    pub name_len: usize,
    pub name: *mut u8,
    pub date_len: usize,
    pub date: *mut u8,
    pub desc_len: usize,
    pub desc: *mut u8,
}

impl Default for DrmVersion {
    fn default() -> Self {
        Self {
            version_major: 0,
            version_minor: 0,
            version_patchlevel: 0,
            name_len: 0,
            name: std::ptr::null_mut(),
            date_len: 0,
            date: std::ptr::null_mut(),
            desc_len: 0,
            desc: std::ptr::null_mut(),
        }
    }
}

pub const DRM_IOCTL_VERSION: u64 =
    drm_iowr(DRM_CMD_VERSION, std::mem::size_of::<DrmVersion>());

/// Strict aggregate buffer-object allocation budget per `.anec` submission
/// (256 MiB, keeping worker peak memory comfortably below `MemoryMax=2G`).
pub const MAX_TOTAL_BO_BYTES: usize = 256 << 20;

pub const fn drm_iowr(nr: u32, size: usize) -> u64 {
    const IOC_WRITE: u32 = 1;
    const IOC_READ: u32 = 2;
    let dir = IOC_READ | IOC_WRITE;
    ((dir as u64) << 30)
        | (((size as u64) & 0x3fff) << 16)
        | ((DRM_IOCTL_BASE as u64) << 8)
        | (nr as u64)
}

#[repr(C)]
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct DrmAneGetCaps {
    pub flags: u32,
    pub size: u32,
    pub abi_version: u32,
    pub chip_family: u32,
    pub section_size: u32,
    pub bind_size: u32,
    pub exec_io_size: u32,
    pub pad: u32,
    pub h16_max_surfaces: u32,
    pub h16_max_outputs: u32,
    pub cap_flags: u64,
}

#[repr(C)]
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct DrmAneBoInit {
    pub handle: u32,
    pub pad: u32,
    pub size: u64,
    pub offset: u64,
}

#[repr(C)]
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct DrmAneBoFree {
    pub handle: u32,
    pub pad: u32,
}

#[repr(C)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct DrmAneSubmit {
    pub tsk_size: u64,
    pub td_count: u32,
    pub td_size: u32,
    pub handles: [u32; DRM_ANE_TILE_COUNT],
    pub btsp_handle: u32,
    pub pad: u32,
}

impl Default for DrmAneSubmit {
    fn default() -> Self {
        Self {
            tsk_size: 0,
            td_count: 0,
            td_size: 0,
            handles: [0; DRM_ANE_TILE_COUNT],
            btsp_handle: 0,
            pad: 0,
        }
    }
}

pub const DRM_IOCTL_ANE_GET_CAPS: u64 =
    drm_iowr(DRM_ANE_CMD_GET_CAPS, std::mem::size_of::<DrmAneGetCaps>());
pub const DRM_IOCTL_ANE_BO_INIT: u64 =
    drm_iowr(DRM_ANE_CMD_BO_INIT, std::mem::size_of::<DrmAneBoInit>());
pub const DRM_IOCTL_ANE_BO_FREE: u64 =
    drm_iowr(DRM_ANE_CMD_BO_FREE, std::mem::size_of::<DrmAneBoFree>());
pub const DRM_IOCTL_ANE_SUBMIT: u64 =
    drm_iowr(DRM_ANE_CMD_SUBMIT, std::mem::size_of::<DrmAneSubmit>());

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum AneError {
    Unavailable(&'static str),
    Failed(String),
}

/// Canonical accelerator identifier string reported by `GetStatus` for a chip family.
pub fn chip_family_name(chip_family: u32) -> Option<&'static str> {
    match chip_family {
        DRM_ANE_CHIP_H13 => Some("apple-h13"),
        DRM_ANE_CHIP_H14 => Some("apple-h14"),
        DRM_ANE_CHIP_H15 => Some("apple-h15"),
        DRM_ANE_CHIP_H16 => Some("apple-h16"),
        _ => None,
    }
}

/// Validate that a signed model manifest's declared `accelerator` matches the
/// hardware `DrmAneGetCaps.chip_family` reported by the kernel driver.
pub fn accelerator_matches_chip_family(manifest_accel: &str, chip_family: u32) -> bool {
    match chip_family {
        DRM_ANE_CHIP_H13 => matches!(manifest_accel, "apple-h13" | "apple-ane-h13"),
        DRM_ANE_CHIP_H14 => matches!(manifest_accel, "apple-h14" | "apple-ane-h14"),
        DRM_ANE_CHIP_H15 => matches!(manifest_accel, "apple-h15" | "apple-ane-h15"),
        DRM_ANE_CHIP_H16 => matches!(manifest_accel, "apple-h16" | "apple-ane-h16"),
        _ => false,
    }
}

/// Set the FIFO network ID field in the bootstrap descriptor header word.
pub fn patch_btsp_nid(btsp_bytes: &mut [u8], nid: u32) {
    if btsp_bytes.len() < 4 {
        return;
    }
    let w0 = u32::from_le_bytes([btsp_bytes[0], btsp_bytes[1], btsp_bytes[2], btsp_bytes[3]]);
    let patched = (w0 & 0x0f00_ffff) | ((nid & 0xff) << 16);
    btsp_bytes[0..4].copy_from_slice(&patched.to_le_bytes());
}

#[cfg(all(target_os = "linux", target_arch = "aarch64"))]
pub mod linux_client {
    use super::*;
    use crate::backends::apple_ane::anec::{
        pack_fp16_surface, parse_anec_header, unpack_fp16_surface, ANEC_HEADER_SIZE,
        BAR_ROLE_INPUT, BAR_ROLE_OUTPUT,
    };
    use std::ffi::CString;
    use std::fs::File;
    use std::os::fd::{AsRawFd, FromRawFd, OwnedFd};

    fn align_up(v: usize, align: usize) -> Result<usize, AneError> {
        let mask = align - 1;
        v.checked_add(mask)
            .map(|n| n & !mask)
            .ok_or_else(|| AneError::Failed("BO alignment overflow".into()))
    }

    fn kernel_page_size() -> usize {
        // SAFETY: POSIX sysconf(_SC_PAGESIZE) has no preconditions.
        let ps = unsafe { libc::sysconf(libc::_SC_PAGESIZE) };
        if ps > 0 {
            ps as usize
        } else {
            16384
        }
    }

    fn is_valid_accel_node_name(name: &str) -> bool {
        let Some(rest) = name.strip_prefix("accel") else {
            return false;
        };
        !rest.is_empty() && rest.len() <= 4 && rest.bytes().all(|b| b.is_ascii_digit())
    }

    fn open_chr_nofollow(path: &str) -> Result<File, AneError> {
        let cpath = CString::new(path).map_err(|_| AneError::Unavailable("no_accelerator"))?;
        let flags = libc::O_RDWR | libc::O_NOFOLLOW | libc::O_NONBLOCK | libc::O_CLOEXEC;
        // SAFETY: valid NUL-terminated path and POSIX open flags.
        let fd = unsafe { libc::open(cpath.as_ptr(), flags) };
        if fd < 0 {
            return Err(AneError::Unavailable("no_accelerator"));
        }
        // SAFETY: newly opened FD owned by this function.
        let owned = unsafe { OwnedFd::from_raw_fd(fd) };
        let mut st: libc::stat = unsafe { std::mem::zeroed() };
        if unsafe { libc::fstat(owned.as_raw_fd(), &mut st) } != 0 {
            return Err(AneError::Unavailable("no_accelerator"));
        }
        if (st.st_mode & libc::S_IFMT) != libc::S_IFCHR {
            return Err(AneError::Unavailable("not_char_device"));
        }
        Ok(File::from(owned))
    }

    /// Resolve a udev-managed symlink under `/dev/accel/` strictly to
    /// `/dev/accel/accel[0-9]+`, or open a direct character node with
    /// `O_NOFOLLOW | O_NONBLOCK | O_CLOEXEC`. Falls back to `fallback` if
    /// configured and the primary path is absent.
    fn open_accel_file(path: &str, fallback: Option<&str>) -> Result<File, AneError> {
        if path.starts_with("/dev/accel/") {
            if let Ok(target) = std::fs::read_link(path) {
                if let Some(raw) = target.to_str() {
                    let name = raw.strip_prefix("/dev/accel/").unwrap_or(raw);
                    if is_valid_accel_node_name(name) {
                        let resolved = format!("/dev/accel/{name}");
                        if let Ok(f) = open_chr_nofollow(&resolved) {
                            return Ok(f);
                        }
                    }
                }
            } else if let Ok(f) = open_chr_nofollow(path) {
                return Ok(f);
            }
            if let Some(fb) = fallback {
                if let Ok(f) = open_chr_nofollow(fb) {
                    return Ok(f);
                }
            }
            return Err(AneError::Unavailable("no_accelerator"));
        }
        open_chr_nofollow(path)
    }

    fn verify_drm_driver(file: &File, expected_driver: &str) -> Result<(), AneError> {
        let mut name_buf = [0u8; 32];
        let mut ver = DrmVersion {
            name_len: name_buf.len(),
            name: name_buf.as_mut_ptr(),
            ..DrmVersion::default()
        };
        // SAFETY: driver-independent DRM_IOCTL_VERSION writes at most `name_len`
        // bytes into `name_buf` on an open DRM/accel char device FD.
        let rc = unsafe {
            libc::ioctl(
                file.as_raw_fd(),
                DRM_IOCTL_VERSION as _,
                &mut ver as *mut DrmVersion,
            )
        };
        if rc != 0 {
            return Err(AneError::Unavailable("driver_version_failed"));
        }
        let expected = expected_driver.as_bytes();
        let nlen = ver.name_len.min(name_buf.len());
        if ver.name_len != expected.len() || &name_buf[..nlen] != expected {
            return Err(AneError::Unavailable("driver_mismatch"));
        }
        Ok(())
    }

    pub struct AneDevice {
        file: File,
        pub caps: DrmAneGetCaps,
        max_total_bo_bytes: usize,
    }

    /// RAII accelerator buffer object mapped via `mmap`. Unmaps memory and
    /// releases the kernel GEM handle automatically on `Drop`.
    pub struct AneBo<'a> {
        dev: &'a AneDevice,
        handle: u32,
        size: usize,
        map_len: usize,
        ptr: *mut u8,
    }

    impl AneBo<'_> {
        pub fn handle(&self) -> u32 {
            self.handle
        }

        pub fn size(&self) -> usize {
            self.size
        }

        pub fn as_slice(&self) -> &[u8] {
            // SAFETY: `ptr` is a valid read/write mmap of at least `size` bytes
            // owned uniquely by this `AneBo` until `Drop`.
            unsafe { std::slice::from_raw_parts(self.ptr, self.size) }
        }

        pub fn as_mut_slice(&mut self) -> &mut [u8] {
            // SAFETY: `&mut self` guarantees exclusive access to the mapping.
            unsafe { std::slice::from_raw_parts_mut(self.ptr, self.size) }
        }
    }

    impl Drop for AneBo<'_> {
        fn drop(&mut self) {
            // SAFETY: unmaps the mapping created in `alloc_bo` exactly once.
            unsafe {
                libc::munmap(self.ptr.cast(), self.map_len);
            }
            let _ = self.dev.free_handle(self.handle);
        }
    }

    impl AneDevice {
        pub fn open_with_config(
            path: &str,
            fallback: Option<&str>,
            expected_driver: &str,
            max_total_bo_bytes: usize,
        ) -> Result<Self, AneError> {
            let file = open_accel_file(path, fallback)?;
            verify_drm_driver(&file, expected_driver)?;
            let mut caps = DrmAneGetCaps {
                size: std::mem::size_of::<DrmAneGetCaps>() as u32,
                ..DrmAneGetCaps::default()
            };
            // SAFETY: ioctl fills DrmAneGetCaps on an open accel char-device FD.
            let rc = unsafe {
                libc::ioctl(
                    file.as_raw_fd(),
                    DRM_IOCTL_ANE_GET_CAPS as _,
                    &mut caps as *mut DrmAneGetCaps,
                )
            };
            if rc != 0 {
                return Err(AneError::Unavailable("caps_failed"));
            }
            if caps.size < 16 || caps.abi_version != DRM_ANE_ABI_V1 {
                return Err(AneError::Unavailable("abi_mismatch"));
            }
            Ok(Self {
                file,
                caps,
                max_total_bo_bytes: max_total_bo_bytes.min(MAX_TOTAL_BO_BYTES),
            })
        }

        pub fn accelerator_name(&self) -> &'static str {
            chip_family_name(self.caps.chip_family).unwrap_or("apple-ane")
        }

        pub fn alloc_bo(&self, size: usize) -> Result<AneBo<'_>, AneError> {
            if size == 0 || size > self.max_total_bo_bytes {
                return Err(AneError::Failed("invalid_bo_size".into()));
            }
            let map_len = align_up(size, kernel_page_size())?;
            let mut init = DrmAneBoInit {
                handle: 0,
                pad: 0,
                size: size as u64,
                offset: 0,
            };
            // SAFETY: ioctl operates on our open accel FD with a valid DrmAneBoInit.
            let rc = unsafe {
                libc::ioctl(
                    self.file.as_raw_fd(),
                    DRM_IOCTL_ANE_BO_INIT as _,
                    &mut init as *mut DrmAneBoInit,
                )
            };
            if rc != 0 {
                return Err(AneError::Failed("bo_init_failed".into()));
            }
            // SAFETY: mmap maps our newly allocated BO offset.
            let ptr = unsafe {
                libc::mmap(
                    std::ptr::null_mut(),
                    map_len,
                    libc::PROT_READ | libc::PROT_WRITE,
                    libc::MAP_SHARED,
                    self.file.as_raw_fd(),
                    init.offset as libc::off_t,
                )
            };
            if ptr == libc::MAP_FAILED {
                let _ = self.free_handle(init.handle);
                return Err(AneError::Failed("bo_mmap_failed".into()));
            }
            Ok(AneBo {
                dev: self,
                handle: init.handle,
                size,
                map_len,
                ptr: ptr.cast::<u8>(),
            })
        }

        fn free_handle(&self, handle: u32) -> Result<(), AneError> {
            let mut f = DrmAneBoFree { handle, pad: 0 };
            // SAFETY: ioctl frees a BO handle owned by this file descriptor.
            let rc = unsafe {
                libc::ioctl(
                    self.file.as_raw_fd(),
                    DRM_IOCTL_ANE_BO_FREE as _,
                    &mut f as *mut DrmAneBoFree,
                )
            };
            if rc != 0 {
                return Err(AneError::Failed("bo_free_failed".into()));
            }
            Ok(())
        }

        pub fn run_anec(
            &self,
            anec_bytes: &[u8],
            input_surfaces: &[(u8, &[u8])],
        ) -> Result<Vec<(u8, Vec<u8>)>, AneError> {
            let hdr = parse_anec_header(anec_bytes).map_err(AneError::Failed)?;
            let cmd_krn_u64 = hdr
                .tsk_size
                .checked_add(hdr.krn_size)
                .ok_or_else(|| AneError::Failed("anec_size_overflow".into()))?;
            let cmd_krn_size = usize::try_from(cmd_krn_u64)
                .map_err(|_| AneError::Failed("anec_size_overflow".into()))?;
            let cmd_alloc_size = cmd_krn_size.max((hdr.tsk_size as usize).saturating_add(1));

            // Validate caller provided exact inputs for every BAR_ROLE_INPUT slot.
            let expected_inputs = hdr.input_slots();
            if input_surfaces.len() != expected_inputs.len() {
                return Err(AneError::Failed("input_slot_count_mismatch".into()));
            }
            for &slot in &expected_inputs {
                let Some((_, data)) = input_surfaces.iter().find(|(s, _)| *s == slot) else {
                    return Err(AneError::Failed("missing_input_slot".into()));
                };
                let layout = hdr.surface_layout(slot).map_err(AneError::Failed)?;
                if data.len() != layout.logical_bytes {
                    return Err(AneError::Failed("input_size_mismatch".into()));
                }
            }

            // Enforce aggregate BO memory budget before allocating any kernel BO.
            let mut total_bo_bytes = cmd_alloc_size
                .checked_add(hdr.td_size as usize)
                .ok_or_else(|| AneError::Failed("bo_budget_overflow".into()))?;
            for slot in 3..DRM_ANE_TILE_COUNT {
                let tsz = hdr.tiles[slot] as usize;
                if tsz > 0 {
                    total_bo_bytes = total_bo_bytes
                        .checked_add(tsz)
                        .ok_or_else(|| AneError::Failed("bo_budget_overflow".into()))?;
                }
            }
            if total_bo_bytes > self.max_total_bo_bytes {
                return Err(AneError::Failed("bo_budget_exceeded".into()));
            }

            let mut cmd_bo = self.alloc_bo(cmd_alloc_size)?;
            let mut btsp_bo = self.alloc_bo(hdr.td_size as usize)?;

            cmd_bo.as_mut_slice()[..cmd_krn_size]
                .copy_from_slice(&anec_bytes[ANEC_HEADER_SIZE..ANEC_HEADER_SIZE + cmd_krn_size]);
            btsp_bo.as_mut_slice()[..hdr.td_size as usize]
                .copy_from_slice(&anec_bytes[ANEC_HEADER_SIZE..ANEC_HEADER_SIZE + hdr.td_size as usize]);
            patch_btsp_nid(btsp_bo.as_mut_slice(), DRM_ANE_FIFO_NID);

            let mut submit = DrmAneSubmit {
                tsk_size: hdr.tsk_size,
                td_count: hdr.td_count,
                td_size: hdr.td_size,
                handles: [0; DRM_ANE_TILE_COUNT],
                btsp_handle: btsp_bo.handle(),
                pad: 0,
            };
            submit.handles[0] = cmd_bo.handle();

            // Every AneBo is owned by `allocated` and freed automatically on Drop.
            let mut allocated: Vec<(u8, AneBo<'_>)> = Vec::new();
            for slot in 3..DRM_ANE_TILE_COUNT {
                if hdr.tiles[slot] == 0 {
                    continue;
                }
                let bo = self.alloc_bo(hdr.tiles[slot] as usize)?;
                submit.handles[slot] = bo.handle();
                allocated.push((slot as u8, bo));
            }

            for (slot, bo) in &mut allocated {
                if hdr.bar_roles[*slot as usize] == BAR_ROLE_INPUT {
                    let (_, data) = input_surfaces
                        .iter()
                        .find(|(b, _)| *b == *slot)
                        .ok_or_else(|| AneError::Failed("missing_input_slot".into()))?;
                    let layout = hdr.surface_layout(*slot).map_err(AneError::Failed)?;
                    pack_fp16_surface(&layout, data, bo.as_mut_slice())
                        .map_err(|e| AneError::Failed(e.into()))?;
                }
            }

            // SAFETY: ioctl submits our verified BO handles to the accel device.
            let rc = unsafe {
                libc::ioctl(
                    self.file.as_raw_fd(),
                    DRM_IOCTL_ANE_SUBMIT as _,
                    &mut submit as *mut DrmAneSubmit,
                )
            };

            if rc != 0 {
                return Err(AneError::Failed("submit_failed".into()));
            }

            let mut outputs = Vec::new();
            for (slot, bo) in &allocated {
                if hdr.bar_roles[*slot as usize] == BAR_ROLE_OUTPUT {
                    let layout = hdr.surface_layout(*slot).map_err(AneError::Failed)?;
                    let unpacked = unpack_fp16_surface(&layout, bo.as_slice())
                        .map_err(|e| AneError::Failed(e.into()))?;
                    outputs.push((*slot, unpacked));
                }
            }
            Ok(outputs)
        }
    }
}

#[cfg(not(all(target_os = "linux", target_arch = "aarch64")))]
pub mod linux_client {
    use super::{chip_family_name, AneError, DrmAneGetCaps};

    pub struct AneDevice {
        pub caps: DrmAneGetCaps,
    }

    impl AneDevice {
        pub fn open_with_config(
            _path: &str,
            _fallback: Option<&str>,
            _expected_driver: &str,
            _max_total_bo_bytes: usize,
        ) -> Result<Self, AneError> {
            Err(AneError::Unavailable("no_accelerator"))
        }

        pub fn accelerator_name(&self) -> &'static str {
            chip_family_name(self.caps.chip_family).unwrap_or("apple-ane")
        }

        pub fn run_anec(
            &self,
            _anec_bytes: &[u8],
            _input_surfaces: &[(u8, &[u8])],
        ) -> Result<Vec<(u8, Vec<u8>)>, AneError> {
            Err(AneError::Unavailable("no_accelerator"))
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::mem::size_of;

    #[test]
    fn uapi_struct_sizes_and_ioctl_numbers() {
        #[cfg(target_pointer_width = "64")]
        {
            assert_eq!(size_of::<DrmVersion>(), 64);
            assert_eq!(DRM_IOCTL_VERSION, 0xc040_6400);
        }
        assert_eq!(size_of::<DrmAneGetCaps>(), 48);
        assert_eq!(size_of::<DrmAneBoInit>(), 24);
        assert_eq!(size_of::<DrmAneBoFree>(), 8);
        assert_eq!(size_of::<DrmAneSubmit>(), 152);
        assert_eq!(DRM_IOCTL_ANE_GET_CAPS, 0xc030_6440);
        assert_eq!(DRM_IOCTL_ANE_BO_INIT, 0xc018_6441);
        assert_eq!(DRM_IOCTL_ANE_BO_FREE, 0xc008_6442);
        assert_eq!(DRM_IOCTL_ANE_SUBMIT, 0xc098_6443);

        assert!(accelerator_matches_chip_family("apple-h13", DRM_ANE_CHIP_H13));
        assert!(accelerator_matches_chip_family("apple-ane-h13", DRM_ANE_CHIP_H13));
        assert!(!accelerator_matches_chip_family("apple-h16", DRM_ANE_CHIP_H13));
        assert!(!accelerator_matches_chip_family("apple-h13", 99));

        let mut btsp = [0u8; 8];
        btsp[0..4].copy_from_slice(&0x0200_0000u32.to_le_bytes());
        patch_btsp_nid(&mut btsp, DRM_ANE_FIFO_NID);
        assert_eq!(
            u32::from_le_bytes([btsp[0], btsp[1], btsp[2], btsp[3]]),
            0x0240_0000
        );
    }
}
