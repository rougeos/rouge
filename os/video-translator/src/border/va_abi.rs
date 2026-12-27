//! libva's structures and numbers (NOTICE). Their meaning is in libva's own documentation, in the
//! header named above each group; bit fields are plain numbers here, read with `bit`.
use super::plain::readable;

/// Bit `at` of a C bit field that starts at the lowest bit, as on both of our processors.
pub fn bit(fields: u32, at: u32) -> bool {
    fields >> at & 1 == 1
}

// va.h, "Pre-defined profile types" and the HEVC picture flags.
pub const PROFILE_HEVC_MAIN: i32 = 17;
pub const PROFILE_HEVC_MAIN10: i32 = 18;
pub const PICTURE_HEVC_INVALID: u32 = 0x01;
pub const PICTURE_HEVC_FIELD_PIC: u32 = 0x02;
pub const PICTURE_HEVC_BOTTOM_FIELD: u32 = 0x04;
pub const PICTURE_HEVC_LONG_TERM_REFERENCE: u32 = 0x08;
pub const PICTURE_HEVC_RPS_ST_CURR_BEFORE: u32 = 0x10;
pub const PICTURE_HEVC_RPS_ST_CURR_AFTER: u32 = 0x20;
pub const PICTURE_HEVC_RPS_LT_CURR: u32 = 0x40;
pub const INVALID_SURFACE: u32 = 0xffff_ffff;
pub const SLICE_DATA_FLAG_ALL: u32 = 0;

// va_dec_hevc.h.
readable! {
    pub struct PictureHevc {
        pub surface: u32,
        pub order_count: i32,
        pub flags: u32,
        pub reserved: [u32; 4],
    }
    pub struct PictureParametersHevc {
        pub current: PictureHevc,
        pub references: [PictureHevc; 15],
        pub pic_width_in_luma_samples: u16,
        pub pic_height_in_luma_samples: u16,
        pub pic_fields: u32,
        pub sps_max_dec_pic_buffering_minus1: u8,
        pub bit_depth_luma_minus8: u8,
        pub bit_depth_chroma_minus8: u8,
        pub pcm_sample_bit_depth_luma_minus1: u8,
        pub pcm_sample_bit_depth_chroma_minus1: u8,
        pub log2_min_luma_coding_block_size_minus3: u8,
        pub log2_diff_max_min_luma_coding_block_size: u8,
        pub log2_min_transform_block_size_minus2: u8,
        pub log2_diff_max_min_transform_block_size: u8,
        pub log2_min_pcm_luma_coding_block_size_minus3: u8,
        pub log2_diff_max_min_pcm_luma_coding_block_size: u8,
        pub max_transform_hierarchy_depth_intra: u8,
        pub max_transform_hierarchy_depth_inter: u8,
        pub init_qp_minus26: i8,
        pub diff_cu_qp_delta_depth: u8,
        pub pps_cb_qp_offset: i8,
        pub pps_cr_qp_offset: i8,
        pub log2_parallel_merge_level_minus2: u8,
        pub num_tile_columns_minus1: u8,
        pub num_tile_rows_minus1: u8,
        pub column_width_minus1: [u16; 19],
        pub row_height_minus1: [u16; 21],
        pub slice_parsing_fields: u32,
        pub log2_max_pic_order_cnt_lsb_minus4: u8,
        pub num_short_term_ref_pic_sets: u8,
        pub num_long_term_ref_pic_sps: u8,
        pub num_ref_idx_l0_default_active_minus1: u8,
        pub num_ref_idx_l1_default_active_minus1: u8,
        pub pps_beta_offset_div2: i8,
        pub pps_tc_offset_div2: i8,
        pub num_extra_slice_header_bits: u8,
        pub st_rps_bits: u32,
        pub reserved: [u32; 8],
    }
    pub struct SliceParametersHevc {
        pub slice_data_size: u32,
        pub slice_data_offset: u32,
        pub slice_data_flag: u32,
        pub slice_data_byte_offset: u32,
        pub slice_segment_address: u32,
        pub lists: [[u8; 15]; 2],
        pub flags: u32,
        pub collocated_ref_idx: u8,
        pub num_ref_idx_l0_active_minus1: u8,
        pub num_ref_idx_l1_active_minus1: u8,
        pub slice_qp_delta: i8,
        pub slice_cb_qp_offset: i8,
        pub slice_cr_qp_offset: i8,
        pub slice_beta_offset_div2: i8,
        pub slice_tc_offset_div2: i8,
        pub luma_log2_weight_denom: u8,
        pub delta_chroma_log2_weight_denom: i8,
        pub delta_luma_weight_l0: [i8; 15],
        pub luma_offset_l0: [i8; 15],
        pub delta_chroma_weight_l0: [[i8; 2]; 15],
        pub chroma_offset_l0: [[i8; 2]; 15],
        pub delta_luma_weight_l1: [i8; 15],
        pub luma_offset_l1: [i8; 15],
        pub delta_chroma_weight_l1: [[i8; 2]; 15],
        pub chroma_offset_l1: [[i8; 2]; 15],
        pub five_minus_max_num_merge_cand: u8,
        pub num_entry_point_offsets: u16,
        pub entry_offset_to_subset_array: u16,
        pub slice_data_num_emu_prevn_bytes: u16,
        pub reserved: [u32; 2],
    }
    pub struct MatrixHevc {
        pub list_4x4: [[u8; 16]; 6],
        pub list_8x8: [[u8; 64]; 6],
        pub list_16x16: [[u8; 64]; 6],
        pub list_32x32: [[u8; 64]; 2],
        pub dc_16x16: [u8; 6],
        pub dc_32x32: [u8; 2],
        pub reserved: [u32; 4],
    }
}

// The sizes and places that a C compiler gives them (libva 2.22.0).
const _: () = {
    use std::mem::{offset_of, size_of};
    assert!(size_of::<PictureHevc>() == 28);
    assert!(size_of::<PictureParametersHevc>() == 604);
    assert!(offset_of!(PictureParametersHevc, pic_fields) == 452);
    assert!(offset_of!(PictureParametersHevc, column_width_minus1) == 476);
    assert!(offset_of!(PictureParametersHevc, slice_parsing_fields) == 556);
    assert!(offset_of!(PictureParametersHevc, st_rps_bits) == 568);
    assert!(size_of::<SliceParametersHevc>() == 264);
    assert!(offset_of!(SliceParametersHevc, lists) == 20);
    assert!(offset_of!(SliceParametersHevc, flags) == 52);
    assert!(offset_of!(SliceParametersHevc, collocated_ref_idx) == 56);
    assert!(offset_of!(SliceParametersHevc, chroma_offset_l1) == 216);
    assert!(offset_of!(SliceParametersHevc, num_entry_point_offsets) == 248);
    assert!(offset_of!(SliceParametersHevc, slice_data_num_emu_prevn_bytes) == 252);
    assert!(size_of::<MatrixHevc>() == 1016);
};
