// SPDX-License-Identifier: GPL-3.0-only
//! Linux `DRM_IOCTL_ANE_*` ABI v1 userspace client (`drm/ane_accel.h`).
//!
//! Portable ABI definitions compile on every target; actual `/dev/accel/accel0`
//! ioctl and mmap execution is guarded with `#[cfg(target_os = "linux")]`.

pub const DRM_IOCTL_BASE: u32 = b'd' as u32;
pub const DRM_COMMAND_BASE: u32 = 0x40;

pub const DRM_ANE_ABI_V1: u32 = 1;
pub const DRM_ANE_CHIP_H13: u32 = 13;
pub const DRM_ANE_TILE_COUNT: usize = 0x20;
pub const DRM_ANE_FIFO_NID: u32 = 0x40;
pub const DRM_ANE_CMD_GRAN: usize = 0x10;

pub const DRM_ANE_CMD_GET_CAPS: u32 = DRM_COMMAND_BASE;
pub const DRM_ANE_CMD_BO_INIT: u32 = DRM_COMMAND_BASE + 0x01;
pub const DRM_ANE_CMD_BO_FREE: u32 = DRM_COMMAND_BASE + 0x02;
pub const DRM_ANE_CMD_SUBMIT: u32 = DRM_COMMAND_BASE + 0x03;

pub const DEFAULT_ACCEL_DEVICE: &str = "/dev/accel/accel0";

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

/// Set the FIFO network ID field in the bootstrap descriptor header word.
pub fn patch_btsp_nid(btsp_bytes: &mut [u8], nid: u32) {
    if btsp_bytes.len() < 4 {
        return;
    }
    let w0 = u32::from_le_bytes([btsp_bytes[0], btsp_bytes[1], btsp_bytes[2], btsp_bytes[3]]);
    let patched = (w0 & 0x0f00_ffff) | ((nid & 0xff) << 16);
    btsp_bytes[0..4].copy_from_slice(&patched.to_le_bytes());
}

/// Probe accelerator availability without panicking.
pub fn probe_accelerator(device_path: &str) -> (bool, &'static str) {
    match linux_client::AneDevice::open(device_path) {
        Ok(_) => (true, "apple-ane"),
        Err(_) => (false, "none"),
    }
}

#[cfg(target_os = "linux")]
pub mod linux_client {
    use super::*;
    use crate::anec::{parse_anec_header, ANEC_HEADER_SIZE, BAR_ROLE_INPUT, BAR_ROLE_OUTPUT};
    use std::fs::{File, OpenOptions};
    use std::os::fd::AsRawFd;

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

    pub struct AneDevice {
        file: File,
        pub caps: DrmAneGetCaps,
    }

    pub struct AneBo {
        pub handle: u32,
        pub size: usize,
        pub map_len: usize,
        pub ptr: *mut u8,
    }

    impl AneDevice {
        pub fn open(path: &str) -> Result<Self, AneError> {
            let file = OpenOptions::new()
                .read(true)
                .write(true)
                .open(path)
                .map_err(|_| AneError::Unavailable("no_accelerator"))?;
            let mut caps = DrmAneGetCaps::default();
            // SAFETY: ioctl fills DrmAneGetCaps on an open accel device FD.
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
            Ok(Self { file, caps })
        }

        pub fn alloc_bo(&self, size: usize) -> Result<AneBo, AneError> {
            if size == 0 || size > (512 << 20) {
                return Err(AneError::Failed("invalid BO size".into()));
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

        pub fn free_bo(&self, bo: AneBo) {
            // SAFETY: unmaps the mapping created in alloc_bo once.
            unsafe {
                libc::munmap(bo.ptr.cast(), bo.map_len);
            }
            let _ = self.free_handle(bo.handle);
        }

        pub fn run_anec(
            &self,
            anec_bytes: &[u8],
            input_surfaces: &[(u8, &[u8])],
        ) -> Result<Vec<(u8, Vec<u8>)>, AneError> {
            let hdr = parse_anec_header(anec_bytes).map_err(AneError::Failed)?;
            if hdr.tsk_size == 0 || (hdr.tsk_size as usize) % DRM_ANE_CMD_GRAN != 0 {
                return Err(AneError::Failed("invalid_tsk_size".into()));
            }
            if hdr.td_count == 0 || hdr.td_count > 0xffff {
                return Err(AneError::Failed("invalid_td_count".into()));
            }
            if hdr.td_size < 4 || hdr.td_size > 0x40000 || (hdr.td_size & 3) != 0 {
                return Err(AneError::Failed("invalid_td_size".into()));
            }
            let span = hdr
                .td_count
                .checked_mul(hdr.td_size)
                .ok_or_else(|| AneError::Failed("td_span_overflow".into()))?;
            if u64::from(span) > hdr.tsk_size {
                return Err(AneError::Failed("td_span_exceeds_tsk".into()));
            }
            let cmd_krn_u64 = hdr
                .tsk_size
                .checked_add(hdr.krn_size)
                .ok_or_else(|| AneError::Failed("anec_size_overflow".into()))?;
            let cmd_krn_size = usize::try_from(cmd_krn_u64)
                .map_err(|_| AneError::Failed("anec_size_overflow".into()))?;
            if ANEC_HEADER_SIZE.saturating_add(cmd_krn_size) > anec_bytes.len() {
                return Err(AneError::Failed("anec_truncated".into()));
            }
            let cmd_alloc_size = cmd_krn_size.max((hdr.tsk_size as usize).saturating_add(1));
            let cmd_bo = self.alloc_bo(cmd_alloc_size)?;
            let btsp_bo = match self.alloc_bo(hdr.td_size as usize) {
                Ok(b) => b,
                Err(e) => {
                    self.free_bo(cmd_bo);
                    return Err(e);
                }
            };

            // SAFETY: bounds checked above; cmd_bo.size >= cmd_krn_size and btsp_bo.size >= td_size.
            unsafe {
                std::ptr::copy_nonoverlapping(
                    anec_bytes.as_ptr().add(ANEC_HEADER_SIZE),
                    cmd_bo.ptr,
                    cmd_krn_size,
                );
                std::ptr::copy_nonoverlapping(
                    anec_bytes.as_ptr().add(ANEC_HEADER_SIZE),
                    btsp_bo.ptr,
                    hdr.td_size as usize,
                );
                let btsp_slice = std::slice::from_raw_parts_mut(btsp_bo.ptr, hdr.td_size as usize);
                patch_btsp_nid(btsp_slice, DRM_ANE_FIFO_NID);
            }

            let mut submit = DrmAneSubmit {
                tsk_size: hdr.tsk_size,
                td_count: hdr.td_count,
                td_size: hdr.td_size,
                handles: [0; DRM_ANE_TILE_COUNT],
                btsp_handle: btsp_bo.handle,
                pad: 0,
            };
            submit.handles[0] = cmd_bo.handle;

            let mut allocated: Vec<(u8, AneBo)> = Vec::new();
            let mut alloc_err: Option<AneError> = None;
            if hdr.tiles[3] > 0 {
                match self.alloc_bo(hdr.tiles[3] as usize) {
                    Ok(sbo) => {
                        submit.handles[3] = sbo.handle;
                        allocated.push((3, sbo));
                    }
                    Err(e) => alloc_err = Some(e),
                }
            }
            if alloc_err.is_none() {
                for slot in 4..DRM_ANE_TILE_COUNT {
                    if hdr.tiles[slot] == 0 {
                        continue;
                    }
                    match self.alloc_bo(hdr.tiles[slot] as usize) {
                        Ok(bo) => {
                            submit.handles[slot] = bo.handle;
                            allocated.push((slot as u8, bo));
                        }
                        Err(e) => {
                            alloc_err = Some(e);
                            break;
                        }
                    }
                }
            }

            if let Some(err) = alloc_err {
                for (_, bo) in allocated {
                    self.free_bo(bo);
                }
                self.free_bo(btsp_bo);
                self.free_bo(cmd_bo);
                return Err(err);
            }

            for (slot, bo) in &allocated {
                if hdr.bar_roles[*slot as usize] == BAR_ROLE_INPUT {
                    if let Some((_, data)) = input_surfaces.iter().find(|(b, _)| *b == *slot) {
                        let copy_len = data.len().min(bo.size);
                        // SAFETY: copy_len <= bo.size and <= data.len().
                        unsafe {
                            std::ptr::copy_nonoverlapping(data.as_ptr(), bo.ptr, copy_len);
                        }
                    }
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

            let result = if rc != 0 {
                Err(AneError::Failed("submit_failed".into()))
            } else {
                let mut outputs = Vec::new();
                for (slot, bo) in &allocated {
                    if hdr.bar_roles[*slot as usize] == BAR_ROLE_OUTPUT {
                        let mut out = vec![0u8; bo.size];
                        // SAFETY: out.len() == bo.size.
                        unsafe {
                            std::ptr::copy_nonoverlapping(bo.ptr, out.as_mut_ptr(), bo.size);
                        }
                        outputs.push((*slot, out));
                    }
                }
                Ok(outputs)
            };

            for (_, bo) in allocated {
                self.free_bo(bo);
            }
            self.free_bo(btsp_bo);
            self.free_bo(cmd_bo);
            result
        }
    }
}

#[cfg(not(target_os = "linux"))]
pub mod linux_client {
    use super::AneError;

    pub struct AneDevice;

    impl AneDevice {
        pub fn open(_path: &str) -> Result<Self, AneError> {
            Err(AneError::Unavailable("no_accelerator"))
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
        assert_eq!(size_of::<DrmAneGetCaps>(), 48);
        assert_eq!(size_of::<DrmAneBoInit>(), 24);
        assert_eq!(size_of::<DrmAneBoFree>(), 8);
        assert_eq!(size_of::<DrmAneSubmit>(), 152);
        assert_eq!(DRM_IOCTL_ANE_GET_CAPS, 0xc030_6440);
        assert_eq!(DRM_IOCTL_ANE_BO_INIT, 0xc018_6441);
        assert_eq!(DRM_IOCTL_ANE_BO_FREE, 0xc008_6442);
        assert_eq!(DRM_IOCTL_ANE_SUBMIT, 0xc098_6443);

        let mut btsp = [0u8; 8];
        btsp[0..4].copy_from_slice(&0x0200_0000u32.to_le_bytes());
        patch_btsp_nid(&mut btsp, DRM_ANE_FIFO_NID);
        assert_eq!(
            u32::from_le_bytes([btsp[0], btsp[1], btsp[2], btsp[3]]),
            0x0240_0000
        );
    }
}
