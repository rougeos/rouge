// SPDX-License-Identifier: GPL-3.0-only
//! Precompiled `.anec` binary container header reader.
//!
//! Reads the 4 KiB header of a signed AOT `.anec` bundle and validates sizes
//! and bounds before submitting buffers through the Linux DRM accel UAPI.

pub const ANEC_MAGIC: [u8; 4] = *b"ANEC";
pub const ANEC_VERSION: u32 = 2;
pub const ANEC_HEADER_SIZE: usize = 0x1000;
pub const ANEC_TILE_COUNT: usize = 32;

pub const BAR_ROLE_UNUSED: u8 = 0;
pub const BAR_ROLE_CMD_WEIGHTS: u8 = 1;
pub const BAR_ROLE_SCRATCH: u8 = 2;
pub const BAR_ROLE_OUTPUT: u8 = 3;
pub const BAR_ROLE_INPUT: u8 = 4;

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
    if total_size as usize != bytes.len() {
        return Err(format!(
            "ANEC total_size mismatch: header={} actual={}",
            total_size,
            bytes.len()
        ));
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

    Ok(AnecHeader {
        magic,
        version,
        total_size,
        td_size: ru32(0x10),
        td_count: ru32(0x14),
        tsk_size: ru64(0x18),
        krn_size: ru64(0x20),
        src_count: ru32(0x28),
        dst_count: ru32(0x2c),
        tiles,
        nchw,
        bar_roles,
    })
}
