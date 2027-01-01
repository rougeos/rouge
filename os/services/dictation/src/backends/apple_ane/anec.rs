// SPDX-License-Identifier: GPL-3.0-only
//! Precompiled `.anec` binary container header reader and FP16 surface layout
//! packer/unpacker.
//!
//! Reads and validates the 4 KiB header of a signed AOT `.anec` subgraph,
//! including command/task bounds, BAR roles, tile sizes, and exact NCHW tensor
//! dimensions and DMA strides before submitting buffers through the Linux DRM
//! accel UAPI.

pub const ANEC_MAGIC: [u8; 4] = *b"ANEC";
pub const ANEC_VERSION: u32 = 2;
pub const ANEC_HEADER_SIZE: usize = 0x1000;
pub const ANEC_TILE_COUNT: usize = 32;
pub const ANEC_CMD_GRAN: u64 = 0x10;
pub const ANEC_MAX_TD_COUNT: u32 = 0xffff;
pub const ANEC_MAX_TD_SIZE: u32 = 0x40000;
pub const ANEC_FIRST_IO_SLOT: usize = 3;

pub const BAR_ROLE_UNUSED: u8 = 0;
pub const BAR_ROLE_CMD_WEIGHTS: u8 = 1;
pub const BAR_ROLE_SCRATCH: u8 = 2;
pub const BAR_ROLE_OUTPUT: u8 = 3;
pub const BAR_ROLE_INPUT: u8 = 4;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct AnecSurfaceLayout {
    pub slot: u8,
    pub n: usize,
    pub c: usize,
    pub h: usize,
    pub w: usize,
    pub row_stride_bytes: usize,
    pub plane_stride_bytes: usize,
    pub logical_elems: usize,
    pub logical_bytes: usize,
    pub required_bo_bytes: usize,
    pub tile_bytes: usize,
}

#[derive(Debug, Clone)]
pub struct AnecHeader {
    pub magic: [u8; 4],
    pub version: u32,
    pub total_size: u64,
    pub td_size: u32,
    pub td_count: u32,
    pub tsk_size: u64,
    pub krn_size: u64,
    pub src_count: u32,
    pub dst_count: u32,
    pub tiles: [u32; ANEC_TILE_COUNT],
    pub nchw: [[u64; 6]; ANEC_TILE_COUNT],
    pub bar_roles: [u8; ANEC_TILE_COUNT],
}

impl AnecHeader {
    pub fn input_slots(&self) -> Vec<u8> {
        self.bar_roles
            .iter()
            .enumerate()
            .filter_map(|(i, &r)| (r == BAR_ROLE_INPUT).then_some(i as u8))
            .collect()
    }

    pub fn output_slots(&self) -> Vec<u8> {
        self.bar_roles
            .iter()
            .enumerate()
            .filter_map(|(i, &r)| (r == BAR_ROLE_OUTPUT).then_some(i as u8))
            .collect()
    }

    /// Compute and validate the FP16 tensor layout for an input or output BAR slot.
    pub fn surface_layout(&self, slot: u8) -> Result<AnecSurfaceLayout, String> {
        let idx = usize::from(slot);
        if idx < ANEC_FIRST_IO_SLOT || idx >= ANEC_TILE_COUNT {
            return Err(format!("invalid ANEC I/O slot {slot}"));
        }
        if !matches!(self.bar_roles[idx], BAR_ROLE_INPUT | BAR_ROLE_OUTPUT) {
            return Err(format!(
                "ANEC slot {slot} has non-I/O BAR role {}",
                self.bar_roles[idx]
            ));
        }
        let tile_bytes = usize::try_from(self.tiles[idx])
            .map_err(|_| "ANEC tile size overflow".to_string())?;
        if tile_bytes == 0 {
            return Err(format!("ANEC slot {slot} has zero tile allocation"));
        }
        let row = self.nchw[idx];
        let n = usize::try_from(row[0]).map_err(|_| "ANEC N dim overflow".to_string())?;
        let c = usize::try_from(row[1]).map_err(|_| "ANEC C dim overflow".to_string())?;
        let h = usize::try_from(row[2]).map_err(|_| "ANEC H dim overflow".to_string())?;
        let w = usize::try_from(row[3]).map_err(|_| "ANEC W dim overflow".to_string())?;
        if n == 0 || c == 0 || h == 0 || w == 0 {
            return Err(format!(
                "ANEC slot {slot} has zero tensor dimension ({n}x{c}x{h}x{w})"
            ));
        }

        let logical_elems = n
            .checked_mul(c)
            .and_then(|v| v.checked_mul(h))
            .and_then(|v| v.checked_mul(w))
            .ok_or_else(|| "ANEC tensor element count overflow".to_string())?;
        let logical_bytes = logical_elems
            .checked_mul(2)
            .ok_or_else(|| "ANEC tensor byte count overflow".to_string())?;

        let row_bytes = w
            .checked_mul(2)
            .ok_or_else(|| "ANEC row byte size overflow".to_string())?;
        // ANEC v2 nchw[slot] layout: [N, C, H, W, plane_stride_bytes, row_stride_bytes].
        let row_stride_bytes = if row[5] == 0 {
            row_bytes
        } else {
            usize::try_from(row[5]).map_err(|_| "ANEC row_stride overflow".to_string())?
        };
        if row_stride_bytes < row_bytes || row_stride_bytes % 2 != 0 {
            return Err(format!("ANEC slot {slot} invalid row_stride"));
        }

        let min_plane_stride = h
            .checked_mul(row_stride_bytes)
            .ok_or_else(|| "ANEC plane stride overflow".to_string())?;
        let plane_stride_bytes = if row[4] == 0 {
            min_plane_stride
        } else {
            usize::try_from(row[4]).map_err(|_| "ANEC plane_stride overflow".to_string())?
        };
        if plane_stride_bytes < min_plane_stride || plane_stride_bytes % 2 != 0 {
            return Err(format!("ANEC slot {slot} invalid plane_stride"));
        }

        let required_bo_bytes = n
            .checked_mul(c)
            .and_then(|v| v.checked_mul(plane_stride_bytes))
            .ok_or_else(|| "ANEC required BO size overflow".to_string())?;
        if required_bo_bytes > tile_bytes {
            return Err(format!(
                "ANEC slot {slot} tensor requires {required_bo_bytes} bytes > tile {tile_bytes}"
            ));
        }

        Ok(AnecSurfaceLayout {
            slot,
            n,
            c,
            h,
            w,
            row_stride_bytes,
            plane_stride_bytes,
            logical_elems,
            logical_bytes,
            required_bo_bytes,
            tile_bytes,
        })
    }
}

/// Pack exact dense FP16 bytes `[N, C, H, W]` into a strided BO buffer,
/// zero-filling all padding bytes and rejecting any size mismatch.
pub fn pack_fp16_surface(
    layout: &AnecSurfaceLayout,
    packed_fp16: &[u8],
    bo_bytes: &mut [u8],
) -> Result<(), &'static str> {
    if packed_fp16.len() != layout.logical_bytes {
        return Err("input_size_mismatch");
    }
    if bo_bytes.len() < layout.required_bo_bytes {
        return Err("bo_too_small");
    }
    bo_bytes.fill(0);
    let row_bytes = layout.w * 2;
    if layout.row_stride_bytes == row_bytes
        && layout.plane_stride_bytes == layout.h * row_bytes
    {
        bo_bytes[..layout.logical_bytes].copy_from_slice(packed_fp16);
        return Ok(());
    }
    let mut src_off = 0usize;
    for ni in 0..layout.n {
        for ci in 0..layout.c {
            let plane_off = (ni * layout.c + ci) * layout.plane_stride_bytes;
            for hi in 0..layout.h {
                let dst_off = plane_off + hi * layout.row_stride_bytes;
                bo_bytes[dst_off..dst_off + row_bytes]
                    .copy_from_slice(&packed_fp16[src_off..src_off + row_bytes]);
                src_off += row_bytes;
            }
        }
    }
    Ok(())
}

/// Unpack exact dense FP16 bytes `[N, C, H, W]` from a strided BO buffer,
/// stripping any DMA row/plane padding so padding never becomes spurious frames.
pub fn unpack_fp16_surface(
    layout: &AnecSurfaceLayout,
    bo_bytes: &[u8],
) -> Result<Vec<u8>, &'static str> {
    if bo_bytes.len() < layout.required_bo_bytes {
        return Err("bo_too_small");
    }
    let row_bytes = layout.w * 2;
    if layout.row_stride_bytes == row_bytes
        && layout.plane_stride_bytes == layout.h * row_bytes
    {
        return Ok(bo_bytes[..layout.logical_bytes].to_vec());
    }
    let mut out = vec![0u8; layout.logical_bytes];
    let mut dst_off = 0usize;
    for ni in 0..layout.n {
        for ci in 0..layout.c {
            let plane_off = (ni * layout.c + ci) * layout.plane_stride_bytes;
            for hi in 0..layout.h {
                let src_off = plane_off + hi * layout.row_stride_bytes;
                out[dst_off..dst_off + row_bytes]
                    .copy_from_slice(&bo_bytes[src_off..src_off + row_bytes]);
                dst_off += row_bytes;
            }
        }
    }
    Ok(out)
}

pub fn parse_anec_header(bytes: &[u8]) -> Result<AnecHeader, String> {
    if bytes.len() < ANEC_HEADER_SIZE {
        return Err(format!(
            "ANEC buffer too small: {} < {}",
            bytes.len(),
            ANEC_HEADER_SIZE
        ));
    }
    let ru32 = |o: usize| u32::from_le_bytes([bytes[o], bytes[o + 1], bytes[o + 2], bytes[o + 3]]);
    let ru64 = |o: usize| {
        u64::from_le_bytes([
            bytes[o],
            bytes[o + 1],
            bytes[o + 2],
            bytes[o + 3],
            bytes[o + 4],
            bytes[o + 5],
            bytes[o + 6],
            bytes[o + 7],
        ])
    };

    let mut magic = [0u8; 4];
    magic.copy_from_slice(&bytes[0..4]);
    if magic != ANEC_MAGIC {
        return Err("invalid ANEC magic".into());
    }
    let version = ru32(0x04);
    if version != ANEC_VERSION {
        return Err(format!("unsupported ANEC version {version}"));
    }
    let total_size = ru64(0x08);
    if usize::try_from(total_size) != Ok(bytes.len()) {
        return Err(format!(
            "ANEC total_size mismatch: header={} actual={}",
            total_size,
            bytes.len()
        ));
    }

    let td_size = ru32(0x10);
    let td_count = ru32(0x14);
    let tsk_size = ru64(0x18);
    let krn_size = ru64(0x20);
    let src_count = ru32(0x28);
    let dst_count = ru32(0x2c);

    if tsk_size == 0 || tsk_size % ANEC_CMD_GRAN != 0 {
        return Err("invalid ANEC tsk_size".into());
    }
    if td_count == 0 || td_count > ANEC_MAX_TD_COUNT {
        return Err("invalid ANEC td_count".into());
    }
    if td_size < 4 || td_size > ANEC_MAX_TD_SIZE || (td_size & 3) != 0 {
        return Err("invalid ANEC td_size".into());
    }
    let td_span = u64::from(td_count)
        .checked_mul(u64::from(td_size))
        .ok_or_else(|| "ANEC td span overflow".to_string())?;
    if td_span > tsk_size {
        return Err("ANEC td span exceeds tsk_size".into());
    }
    let cmd_krn_u64 = tsk_size
        .checked_add(krn_size)
        .ok_or_else(|| "ANEC cmd+krn size overflow".to_string())?;
    let cmd_krn_size =
        usize::try_from(cmd_krn_u64).map_err(|_| "ANEC cmd+krn size overflow".to_string())?;
    let needed = ANEC_HEADER_SIZE
        .checked_add(cmd_krn_size)
        .ok_or_else(|| "ANEC total payload overflow".to_string())?;
    if needed > bytes.len() {
        return Err("ANEC command/kernel payload truncated".into());
    }

    let mut tiles = [0u32; ANEC_TILE_COUNT];
    for (i, slot) in tiles.iter_mut().enumerate() {
        *slot = ru32(0x30 + i * 4);
    }
    let mut nchw = [[0u64; 6]; ANEC_TILE_COUNT];
    for (i, row) in nchw.iter_mut().enumerate() {
        for (j, col) in row.iter_mut().enumerate() {
            *col = ru64(0xb0 + (i * 6 + j) * 8);
        }
    }
    let mut bar_roles = [0u8; ANEC_TILE_COUNT];
    bar_roles.copy_from_slice(&bytes[0x6b0..0x6b0 + ANEC_TILE_COUNT]);

    for (slot, &role) in bar_roles.iter().enumerate() {
        if role > BAR_ROLE_INPUT {
            return Err(format!("invalid ANEC bar_role {role} at slot {slot}"));
        }
        if matches!(role, BAR_ROLE_INPUT | BAR_ROLE_OUTPUT) && slot < ANEC_FIRST_IO_SLOT {
            return Err(format!("ANEC I/O role {role} not allowed in slot {slot}"));
        }
    }

    let hdr = AnecHeader {
        magic,
        version,
        total_size,
        td_size,
        td_count,
        tsk_size,
        krn_size,
        src_count,
        dst_count,
        tiles,
        nchw,
        bar_roles,
    };

    let inputs = hdr.input_slots();
    let outputs = hdr.output_slots();
    if inputs.is_empty() || outputs.is_empty() {
        return Err("ANEC header missing input or output BAR role".into());
    }
    if src_count != 0 && src_count as usize != inputs.len() {
        return Err("ANEC src_count mismatch with BAR_ROLE_INPUT count".into());
    }
    if dst_count != 0 && dst_count as usize != outputs.len() {
        return Err("ANEC dst_count mismatch with BAR_ROLE_OUTPUT count".into());
    }
    for slot in inputs.into_iter().chain(outputs.into_iter()) {
        hdr.surface_layout(slot)?;
    }

    Ok(hdr)
}
