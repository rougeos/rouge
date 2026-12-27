//! The kernel's structures and numbers (NOTICE). The pages named here are parts of the kernel's
//! "Linux Media Infrastructure userspace API".
use super::plain::writable;

// "Stateless Codec Control Reference" (ext-ctrls-codec-stateless), from here to the end.
const STATELESS: u32 = 0x00a4_0000 | 0x900;
pub const HEVC_SPS: u32 = STATELESS + 400;
pub const HEVC_PPS: u32 = STATELESS + 401;
pub const HEVC_SLICE_PARAMS: u32 = STATELESS + 402;
pub const HEVC_SCALING_MATRIX: u32 = STATELESS + 403;
pub const HEVC_DECODE_PARAMS: u32 = STATELESS + 404;
pub const HEVC_DECODE_MODE: u32 = STATELESS + 405;
pub const HEVC_START_CODE: u32 = STATELESS + 406;
pub const HEVC_ENTRY_POINT_OFFSETS: u32 = STATELESS + 407;

pub const DECODE_MODE_SLICE_BASED: i64 = 0;
pub const DECODE_MODE_FRAME_BASED: i64 = 1;
pub const START_CODE_NONE: i64 = 0;
pub const START_CODE_ANNEX_B: i64 = 1;

pub const HEVC_SPS_SEPARATE_COLOUR_PLANE: u64 = 1 << 0;
pub const HEVC_SPS_SCALING_LIST_ENABLED: u64 = 1 << 1;
pub const HEVC_SPS_AMP_ENABLED: u64 = 1 << 2;
pub const HEVC_SPS_SAMPLE_ADAPTIVE_OFFSET: u64 = 1 << 3;
pub const HEVC_SPS_PCM_ENABLED: u64 = 1 << 4;
pub const HEVC_SPS_PCM_LOOP_FILTER_DISABLED: u64 = 1 << 5;
pub const HEVC_SPS_LONG_TERM_REF_PICS_PRESENT: u64 = 1 << 6;
pub const HEVC_SPS_TEMPORAL_MVP_ENABLED: u64 = 1 << 7;
pub const HEVC_SPS_STRONG_INTRA_SMOOTHING_ENABLED: u64 = 1 << 8;

pub const HEVC_PPS_DEPENDENT_SLICE_SEGMENT_ENABLED: u64 = 1 << 0;
pub const HEVC_PPS_OUTPUT_FLAG_PRESENT: u64 = 1 << 1;
pub const HEVC_PPS_SIGN_DATA_HIDING_ENABLED: u64 = 1 << 2;
pub const HEVC_PPS_CABAC_INIT_PRESENT: u64 = 1 << 3;
pub const HEVC_PPS_CONSTRAINED_INTRA_PRED: u64 = 1 << 4;
pub const HEVC_PPS_TRANSFORM_SKIP_ENABLED: u64 = 1 << 5;
pub const HEVC_PPS_CU_QP_DELTA_ENABLED: u64 = 1 << 6;
pub const HEVC_PPS_SLICE_CHROMA_QP_OFFSETS_PRESENT: u64 = 1 << 7;
pub const HEVC_PPS_WEIGHTED_PRED: u64 = 1 << 8;
pub const HEVC_PPS_WEIGHTED_BIPRED: u64 = 1 << 9;
pub const HEVC_PPS_TRANSQUANT_BYPASS_ENABLED: u64 = 1 << 10;
pub const HEVC_PPS_TILES_ENABLED: u64 = 1 << 11;
pub const HEVC_PPS_ENTROPY_CODING_SYNC_ENABLED: u64 = 1 << 12;
pub const HEVC_PPS_LOOP_FILTER_ACROSS_TILES_ENABLED: u64 = 1 << 13;
pub const HEVC_PPS_LOOP_FILTER_ACROSS_SLICES_ENABLED: u64 = 1 << 14;
pub const HEVC_PPS_DEBLOCKING_FILTER_OVERRIDE_ENABLED: u64 = 1 << 15;
pub const HEVC_PPS_DISABLE_DEBLOCKING_FILTER: u64 = 1 << 16;
pub const HEVC_PPS_LISTS_MODIFICATION_PRESENT: u64 = 1 << 17;
pub const HEVC_PPS_SLICE_SEGMENT_HEADER_EXTENSION_PRESENT: u64 = 1 << 18;
pub const HEVC_PPS_DEBLOCKING_FILTER_CONTROL_PRESENT: u64 = 1 << 19;
pub const HEVC_PPS_UNIFORM_SPACING: u64 = 1 << 20;

pub const HEVC_DPB_ENTRIES: usize = 16;
pub const HEVC_DPB_LONG_TERM_REFERENCE: u8 = 1;

pub const HEVC_SLICE_SAO_LUMA: u64 = 1 << 0;
pub const HEVC_SLICE_SAO_CHROMA: u64 = 1 << 1;
pub const HEVC_SLICE_TEMPORAL_MVP_ENABLED: u64 = 1 << 2;
pub const HEVC_SLICE_MVD_L1_ZERO: u64 = 1 << 3;
pub const HEVC_SLICE_CABAC_INIT: u64 = 1 << 4;
pub const HEVC_SLICE_COLLOCATED_FROM_L0: u64 = 1 << 5;
pub const HEVC_SLICE_DEBLOCKING_FILTER_DISABLED: u64 = 1 << 7;
pub const HEVC_SLICE_LOOP_FILTER_ACROSS_SLICES_ENABLED: u64 = 1 << 8;
pub const HEVC_SLICE_DEPENDENT_SLICE_SEGMENT: u64 = 1 << 9;

pub const HEVC_DECODE_IRAP_PIC: u64 = 1;
pub const HEVC_DECODE_IDR_PIC: u64 = 2;
pub const HEVC_DECODE_NO_OUTPUT_OF_PRIOR: u64 = 4;

writable! {
    #[derive(Debug, PartialEq, Eq)]
    pub struct HevcSps {
        pub video_parameter_set_id: u8,
        pub seq_parameter_set_id: u8,
        pub pic_width_in_luma_samples: u16,
        pub pic_height_in_luma_samples: u16,
        pub bit_depth_luma_minus8: u8,
        pub bit_depth_chroma_minus8: u8,
        pub log2_max_pic_order_cnt_lsb_minus4: u8,
        pub sps_max_dec_pic_buffering_minus1: u8,
        pub sps_max_num_reorder_pics: u8,
        pub sps_max_latency_increase_plus1: u8,
        pub log2_min_luma_coding_block_size_minus3: u8,
        pub log2_diff_max_min_luma_coding_block_size: u8,
        pub log2_min_luma_transform_block_size_minus2: u8,
        pub log2_diff_max_min_luma_transform_block_size: u8,
        pub max_transform_hierarchy_depth_inter: u8,
        pub max_transform_hierarchy_depth_intra: u8,
        pub pcm_sample_bit_depth_luma_minus1: u8,
        pub pcm_sample_bit_depth_chroma_minus1: u8,
        pub log2_min_pcm_luma_coding_block_size_minus3: u8,
        pub log2_diff_max_min_pcm_luma_coding_block_size: u8,
        pub num_short_term_ref_pic_sets: u8,
        pub num_long_term_ref_pics_sps: u8,
        pub chroma_format_idc: u8,
        pub sps_max_sub_layers_minus1: u8,
        pub reserved: [u8; 6],
        pub flags: u64,
    }
    #[derive(Debug, PartialEq, Eq)]
    pub struct HevcPps {
        pub pic_parameter_set_id: u8,
        pub num_extra_slice_header_bits: u8,
        pub num_ref_idx_l0_default_active_minus1: u8,
        pub num_ref_idx_l1_default_active_minus1: u8,
        pub init_qp_minus26: i8,
        pub diff_cu_qp_delta_depth: u8,
        pub pps_cb_qp_offset: i8,
        pub pps_cr_qp_offset: i8,
        pub num_tile_columns_minus1: u8,
        pub num_tile_rows_minus1: u8,
        pub column_width_minus1: [u8; 20],
        pub row_height_minus1: [u8; 22],
        pub pps_beta_offset_div2: i8,
        pub pps_tc_offset_div2: i8,
        pub log2_parallel_merge_level_minus2: u8,
        pub reserved: u8,
        pub flags: u64,
    }
    #[derive(Debug, PartialEq, Eq)]
    pub struct HevcDpbEntry {
        pub timestamp: u64,
        pub flags: u8,
        pub field_pic: u8,
        pub reserved: u16,
        pub pic_order_cnt_val: i32,
    }
    #[derive(Debug, PartialEq, Eq)]
    pub struct HevcWeights {
        pub delta_luma_weight_l0: [i8; HEVC_DPB_ENTRIES],
        pub luma_offset_l0: [i8; HEVC_DPB_ENTRIES],
        pub delta_chroma_weight_l0: [[i8; 2]; HEVC_DPB_ENTRIES],
        pub chroma_offset_l0: [[i8; 2]; HEVC_DPB_ENTRIES],
        pub delta_luma_weight_l1: [i8; HEVC_DPB_ENTRIES],
        pub luma_offset_l1: [i8; HEVC_DPB_ENTRIES],
        pub delta_chroma_weight_l1: [[i8; 2]; HEVC_DPB_ENTRIES],
        pub chroma_offset_l1: [[i8; 2]; HEVC_DPB_ENTRIES],
        pub luma_log2_weight_denom: u8,
        pub delta_chroma_log2_weight_denom: i8,
    }
    #[derive(Debug, PartialEq, Eq)]
    pub struct HevcSliceParams {
        pub bit_size: u32,
        pub data_byte_offset: u32,
        pub num_entry_point_offsets: u32,
        pub nal_unit_type: u8,
        pub nuh_temporal_id_plus1: u8,
        pub slice_type: u8,
        pub colour_plane_id: u8,
        pub slice_pic_order_cnt: i32,
        pub num_ref_idx_l0_active_minus1: u8,
        pub num_ref_idx_l1_active_minus1: u8,
        pub collocated_ref_idx: u8,
        pub five_minus_max_num_merge_cand: u8,
        pub slice_qp_delta: i8,
        pub slice_cb_qp_offset: i8,
        pub slice_cr_qp_offset: i8,
        pub slice_act_y_qp_offset: i8,
        pub slice_act_cb_qp_offset: i8,
        pub slice_act_cr_qp_offset: i8,
        pub slice_beta_offset_div2: i8,
        pub slice_tc_offset_div2: i8,
        pub pic_struct: u8,
        pub reserved0: [u8; 3],
        pub slice_segment_addr: u32,
        pub ref_idx_l0: [u8; HEVC_DPB_ENTRIES],
        pub ref_idx_l1: [u8; HEVC_DPB_ENTRIES],
        pub short_term_ref_pic_set_size: u16,
        pub long_term_ref_pic_set_size: u16,
        pub weights: HevcWeights,
        pub reserved1: [u8; 2],
        pub flags: u64,
    }
    #[derive(Debug, PartialEq, Eq)]
    pub struct HevcDecodeParams {
        pub pic_order_cnt_val: i32,
        pub short_term_ref_pic_set_size: u16,
        pub long_term_ref_pic_set_size: u16,
        pub num_active_dpb_entries: u8,
        pub num_poc_st_curr_before: u8,
        pub num_poc_st_curr_after: u8,
        pub num_poc_lt_curr: u8,
        pub poc_st_curr_before: [u8; HEVC_DPB_ENTRIES],
        pub poc_st_curr_after: [u8; HEVC_DPB_ENTRIES],
        pub poc_lt_curr: [u8; HEVC_DPB_ENTRIES],
        pub num_delta_pocs_of_ref_rps_idx: u8,
        pub reserved: [u8; 3],
        pub dpb: [HevcDpbEntry; HEVC_DPB_ENTRIES],
        pub flags: u64,
    }
    #[derive(Debug, PartialEq, Eq)]
    pub struct HevcScalingMatrix {
        pub list_4x4: [[u8; 16]; 6],
        pub list_8x8: [[u8; 64]; 6],
        pub list_16x16: [[u8; 64]; 6],
        pub list_32x32: [[u8; 64]; 2],
        pub dc_16x16: [u8; 6],
        pub dc_32x32: [u8; 2],
    }
}
