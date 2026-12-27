//! The kernel's structures and numbers (NOTICE). The pages named here are parts of the kernel's
//! "Linux Media Infrastructure userspace API".
use super::plain::writable;
use std::mem::size_of;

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

// "Codec Control Reference" (ext-ctrls-codec), the menus that list a decoder's profiles
// (v4l2-controls.h).
const CODEC: u32 = 0x0099_0000 | 0x900;
pub const HEVC_PROFILE: u32 = CODEC + 615;
pub const HEVC_PROFILE_MAIN: i64 = 0;
pub const HEVC_PROFILE_MAIN_10: i64 = 2;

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

// "Video Capture Interface" and the ioctl pages of the V4L2 reference (videodev2.h). Pointers
// are 64-bit numbers here: we build for no 32-bit processor. A field named `gap` is one that the
// C compiler leaves between two others.
const fn number(direction: u32, kind: u8, number: u32, size: usize) -> u64 {
    (direction << 30 | (size as u32) << 16 | (kind as u32) << 8 | number) as u64
}
const NEITHER: u32 = 0;
const TO_KERNEL: u32 = 1;
const FROM_KERNEL: u32 = 2;
const BOTH: u32 = 3;
const fn both<T>(at: u32) -> u64 {
    number(BOTH, b'V', at, size_of::<T>())
}

pub const QUERYCAP: u64 = number(FROM_KERNEL, b'V', 0, size_of::<Capability>());
pub const ENUM_FMT: u64 = both::<FormatDescription>(2);
pub const G_FMT: u64 = both::<PictureFormat>(4);
pub const S_FMT: u64 = both::<PictureFormat>(5);
pub const REQBUFS: u64 = both::<RequestBuffers>(8);
pub const QUERYBUF: u64 = both::<Buffer>(9);
pub const QBUF: u64 = both::<Buffer>(15);
pub const EXPBUF: u64 = both::<ExportBuffer>(16);
pub const DQBUF: u64 = both::<Buffer>(17);
pub const STREAMON: u64 = number(TO_KERNEL, b'V', 18, 4);
pub const STREAMOFF: u64 = number(TO_KERNEL, b'V', 19, 4);
pub const QUERYMENU: u64 = both::<QueryMenu>(37);
pub const S_EXT_CTRLS: u64 = both::<ExtControls>(72);
pub const QUERY_EXT_CTRL: u64 = both::<QueryExtControl>(103);

pub const CAP_VIDEO_M2M_MPLANE: u32 = 0x4000;
pub const CAP_VIDEO_M2M: u32 = 0x8000;
pub const CAP_STREAMING: u32 = 0x0400_0000;
pub const CAP_DEVICE_CAPS: u32 = 0x8000_0000;
pub const BUF_TYPE_CAPTURE: u32 = 1;
pub const BUF_TYPE_OUTPUT: u32 = 2;
pub const BUF_TYPE_CAPTURE_MPLANE: u32 = 9;
pub const BUF_TYPE_OUTPUT_MPLANE: u32 = 10;
pub const BUF_FLAG_ERROR: u32 = 0x40;
pub const BUF_FLAG_HOLD_CAPTURE: u32 = 0x200;
pub const BUF_FLAG_REQUEST_FD: u32 = 0x0080_0000;
pub const MEMORY_MMAP: u32 = 1;
pub const MEMORY_DMABUF: u32 = 4;
pub const FIELD_NONE: u32 = 1;
pub const CTRL_FLAG_NEXT: u32 = 0x8000_0000 | 0x4000_0000;
pub const CTRL_FLAG_DYNAMIC_ARRAY: u32 = 0x0800;
pub const CTRL_FLAG_DISABLED: u32 = 0x0001;
pub const CTRL_TYPE_MENU: u32 = 3;
pub const CTRL_WHICH_CURRENT: u32 = 0;
pub const CTRL_WHICH_REQUEST: u32 = 0x0f01_0000;

pub const fn fourcc(code: &[u8; 4]) -> u32 {
    u32::from_le_bytes(*code)
}
// "Compressed Formats" and "Luma+Chroma Formats" (pixfmt-compressed, pixfmt-yuv-planar).
pub const PIX_HEVC_SLICE: u32 = fourcc(b"S265");
pub const PIX_H264_SLICE: u32 = fourcc(b"S264");
pub const PIX_NV12: u32 = fourcc(b"NV12");
pub const PIX_P010: u32 = fourcc(b"P010");

writable! {
    pub struct Capability {
        pub driver: [u8; 16],
        pub card: [u8; 32],
        pub bus: [u8; 32],
        pub version: u32,
        pub capabilities: u32,
        pub device_caps: u32,
        pub reserved: [u32; 3],
    }
    pub struct FormatDescription {
        pub index: u32,
        pub kind: u32,
        pub flags: u32,
        pub description: [u8; 32],
        pub pixel_format: u32,
        pub bus_code: u32,
        pub reserved: [u32; 3],
    }
    /// v4l2_format: `body` holds a `OnePlane` or a `ManyPlanes`.
    pub struct PictureFormat {
        pub kind: u32,
        pub gap: u32,
        pub body: [u64; 25],
    }
    pub struct OnePlane {
        pub width: u32,
        pub height: u32,
        pub pixel_format: u32,
        pub field: u32,
        pub bytes_per_line: u32,
        pub size: u32,
        pub others: [u32; 6],
    }
    pub struct ManyPlanes {
        pub width: u32,
        pub height: u32,
        pub pixel_format: u32,
        pub field: u32,
        pub colour_space: u32,
        /// For each of 8 planes: the size, the bytes in a line, and 12 reserved.
        pub planes: [[u32; 5]; 8],
        pub plane_count: u8,
        pub others: [u8; 11],
    }
    pub struct RequestBuffers {
        pub count: u32,
        pub kind: u32,
        pub memory: u32,
        pub capabilities: u32,
        pub flags: u8,
        pub reserved: [u8; 3],
    }
    pub struct Buffer {
        pub index: u32,
        pub kind: u32,
        pub used: u32,
        pub flags: u32,
        pub field: u32,
        pub gap: u32,
        pub seconds: i64,
        pub microseconds: i64,
        pub timecode: [u32; 4],
        pub sequence: u32,
        pub memory: u32,
        /// An offset, a file or a pointer to planes, by `memory` and `kind`.
        pub place: u64,
        pub length: u32,
        pub reserved: u32,
        pub request: i32,
        pub gap_at_end: u32,
    }
    pub struct Plane {
        pub used: u32,
        pub length: u32,
        pub place: u64,
        pub data_offset: u32,
        pub reserved: [u32; 11],
    }
    pub struct ExportBuffer {
        pub kind: u32,
        pub index: u32,
        pub plane: u32,
        pub flags: u32,
        pub file: i32,
        pub reserved: [u32; 11],
    }
    /// v4l2_ext_control has no gaps in C either; its pointer is in two halves for that.
    pub struct ExtControl {
        pub id: u32,
        pub size: u32,
        pub reserved: u32,
        pub value: [u32; 2],
    }
    pub struct ExtControls {
        pub which: u32,
        pub count: u32,
        pub error_index: u32,
        pub request: i32,
        pub reserved: u32,
        pub gap: u32,
        pub controls: u64,
    }
    pub struct QueryExtControl {
        pub id: u32,
        pub kind: u32,
        pub name: [u8; 32],
        pub minimum: i64,
        pub maximum: i64,
        pub step: u64,
        pub default: i64,
        pub flags: u32,
        pub element_size: u32,
        pub elements: u32,
        pub dimensions: u32,
        pub sizes: [u32; 4],
        pub reserved: [u32; 32],
    }
    pub struct QueryMenu {
        pub id: u32,
        pub index: u32,
        pub name: [u8; 32],
        pub reserved: u32,
    }
}

// "Request API": media-ioc-request-alloc, media-request-ioc-queue, media-request-ioc-reinit.
pub const MEDIA_REQUEST_ALLOC: u64 = number(FROM_KERNEL, b'|', 5, 4);
pub const MEDIA_REQUEST_QUEUE: u64 = number(NEITHER, b'|', 0x80, 0);
pub const MEDIA_REQUEST_REINIT: u64 = number(NEITHER, b'|', 0x81, 0);
// "Buffer Sharing and Synchronization" (dma-buf), "CPU Access to DMA Buffer Objects".
pub const DMA_BUF_SYNC: u64 = number(TO_KERNEL, b'b', 0, 8);
pub const DMA_BUF_SYNC_READ: u64 = 1;
pub const DMA_BUF_SYNC_WRITE: u64 = 2;
pub const DMA_BUF_SYNC_END: u64 = 4;

// What a C compiler says of videodev2.h and v4l2-controls.h.
const _: () = {
    use std::mem::offset_of;
    assert!(QUERYCAP == 0x8068_5600);
    assert!(ENUM_FMT == 0xc040_5602);
    assert!(G_FMT == 0xc0d0_5604);
    assert!(S_FMT == 0xc0d0_5605);
    assert!(REQBUFS == 0xc014_5608);
    assert!(QUERYBUF == 0xc058_5609);
    assert!(QBUF == 0xc058_560f);
    assert!(EXPBUF == 0xc040_5610);
    assert!(DQBUF == 0xc058_5611);
    assert!(STREAMON == 0x4004_5612);
    assert!(STREAMOFF == 0x4004_5613);
    assert!(QUERYMENU == 0xc02c_5625);
    assert!(S_EXT_CTRLS == 0xc020_5648);
    assert!(QUERY_EXT_CTRL == 0xc0e8_5667);
    assert!(offset_of!(Buffer, seconds) == 24);
    assert!(offset_of!(Buffer, place) == 64);
    assert!(offset_of!(Buffer, request) == 80);
    assert!(offset_of!(ExtControls, controls) == 24);
    assert!(offset_of!(ManyPlanes, planes) == 20);
    assert!(offset_of!(ManyPlanes, plane_count) == 180);
    assert!(offset_of!(Plane, data_offset) == 16);
    assert!(offset_of!(QueryExtControl, elements) == 80);
    assert!(size_of::<HevcSps>() == 40);
    assert!(size_of::<HevcPps>() == 64);
    assert!(size_of::<HevcSliceParams>() == 280);
    assert!(offset_of!(HevcSliceParams, weights) == 76);
    assert!(size_of::<HevcDecodeParams>() == 328);
    assert!(offset_of!(HevcDecodeParams, dpb) == 64);
    assert!(size_of::<HevcScalingMatrix>() == 1000);
    assert!(size_of::<Capability>() == 104);
    assert!(size_of::<FormatDescription>() == 64);
    assert!(size_of::<PictureFormat>() == 208);
    assert!(size_of::<OnePlane>() == 48);
    assert!(size_of::<ManyPlanes>() == 192);
    assert!(size_of::<RequestBuffers>() == 20);
    assert!(size_of::<Buffer>() == 88);
    assert!(size_of::<Plane>() == 64);
    assert!(size_of::<ExportBuffer>() == 64);
    assert!(size_of::<ExtControl>() == 20);
    assert!(size_of::<ExtControls>() == 32);
    assert!(size_of::<QueryExtControl>() == 232);
    assert!(size_of::<QueryMenu>() == 44);
};
