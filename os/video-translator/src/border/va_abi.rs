//! libva's structures and numbers (NOTICE). Their meaning is in libva's own documentation, in the
//! header named above each group; bit fields are plain numbers here, read with `bit`.
use super::plain::{readable, writable};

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

// va.h and va_drmcommon.h: configurations, surfaces, images and handles.
pub const ENTRYPOINT_DECODE: i32 = 1;
pub const ATTRIBUTE_NOT_SUPPORTED: u32 = 0x8000_0000;
pub const CONFIG_RT_FORMAT: u32 = 0;
pub const CONFIG_SLICE_MODE: u32 = 6;
pub const CONFIG_MOST_WIDTH: u32 = 18;
pub const CONFIG_MOST_HEIGHT: u32 = 19;
pub const SLICE_MODE_NORMAL: u32 = 1;
pub const RT_YUV420: u32 = 0x001;
pub const RT_YUV420_10: u32 = 0x100;
pub const SURFACE_PIXEL_FORMAT: u32 = 1;
pub const SURFACE_LEAST_WIDTH: u32 = 2;
pub const SURFACE_MOST_WIDTH: u32 = 3;
pub const SURFACE_LEAST_HEIGHT: u32 = 4;
pub const SURFACE_MOST_HEIGHT: u32 = 5;
pub const SURFACE_MEMORY_TYPE: u32 = 6;
pub const SURFACE_EXTERNAL_MEMORY: u32 = 7;
pub const SURFACE_MODIFIERS: u32 = 9;
pub const SURFACE_GETTABLE: u32 = 1;
pub const SURFACE_SETTABLE: u32 = 2;
pub const VALUE_NUMBER: u32 = 1;
pub const VALUE_POINTER: u32 = 3;
pub const MEMORY_VA: u32 = 0x0000_0001;
pub const MEMORY_DRM_PRIME: u32 = 0x2000_0000;
pub const MEMORY_DRM_PRIME_2: u32 = 0x4000_0000;
pub const EXPORT_COMPOSED_LAYERS: u32 = 0x8;
pub const LOWEST_BYTE_FIRST: u32 = 1;
pub const SURFACE_RENDERING: u32 = 1;
pub const SURFACE_READY: u32 = 4;
pub const IMAGE_BUFFER: u32 = 9;

writable! {
    pub struct ConfigAttribute {
        pub kind: u32,
        pub value: u32,
    }
    pub struct SurfaceAttribute {
        pub kind: u32,
        pub flags: u32,
        pub value_kind: u32,
        pub gap: u32,
        /// A number in the lower half, or a pointer.
        pub value: u64,
    }
    pub struct ImageFormat {
        pub fourcc: u32,
        pub byte_order: u32,
        pub bits_per_pixel: u32,
        pub others: [u32; 5],
        pub reserved: [u32; 4],
    }
    pub struct ImageDescription {
        pub id: u32,
        pub format: ImageFormat,
        pub buffer: u32,
        pub width: u16,
        pub height: u16,
        pub size: u32,
        pub planes: u32,
        pub pitches: [u32; 3],
        pub offsets: [u32; 3],
        pub palette: [u32; 3],
        pub reserved: [u32; 4],
    }
    pub struct BufferHandle {
        pub handle: u64,
        pub kind: u32,
        pub memory: u32,
        pub size: u64,
        pub reserved: [u32; 4],
    }
    pub struct ExportedObject {
        pub file: i32,
        pub size: u32,
        pub modifier: u64,
    }
    pub struct ExportedLayer {
        pub format: u32,
        pub planes: u32,
        pub objects: [u32; 4],
        pub offsets: [u32; 4],
        pub pitches: [u32; 4],
    }
    pub struct ExportedSurface {
        pub fourcc: u32,
        pub width: u32,
        pub height: u32,
        pub object_count: u32,
        pub objects: [ExportedObject; 4],
        pub layer_count: u32,
        pub layers: [ExportedLayer; 4],
        pub gap: u32,
    }
}

/// The ways of laying out rows that a player can use, behind a surface's attribute.
#[repr(C)]
pub struct ModifierList {
    pub count: u32,
    pub modifiers: *const u64,
}

// va_backend.h: what libva and a driver share.
use std::ffi::{c_char, c_int, c_void};
type Call = Option<unsafe extern "C" fn()>;
type Context = *mut DriverContext;

#[repr(C)]
pub struct DriverContext {
    pub data: *mut c_void,
    pub table: *mut Table,
    pub other_tables: [*mut c_void; 3],
    pub native_display: *mut c_void,
    pub x11_screen: c_int,
    pub version_major: c_int,
    pub version_minor: c_int,
    pub max_profiles: c_int,
    pub max_entrypoints: c_int,
    pub max_attributes: c_int,
    pub max_image_formats: c_int,
    pub max_subpicture_formats: c_int,
    pub max_display_attributes: c_int,
    pub vendor: *const c_char,
    // What follows is libva's own.
}

/// The calls in libva's order. Those we never offer have no arguments here and stay empty.
#[repr(C)]
pub struct Table {
    pub terminate: Option<unsafe extern "C" fn(Context) -> i32>,
    pub query_config_profiles: Option<unsafe extern "C" fn(Context, *mut i32, *mut c_int) -> i32>,
    pub query_config_entrypoints: Option<unsafe extern "C" fn(Context, i32, *mut i32, *mut c_int) -> i32>,
    pub get_config_attributes:
        Option<unsafe extern "C" fn(Context, i32, i32, *mut ConfigAttribute, c_int) -> i32>,
    pub create_config:
        Option<unsafe extern "C" fn(Context, i32, i32, *mut ConfigAttribute, c_int, *mut u32) -> i32>,
    pub destroy_config: Option<unsafe extern "C" fn(Context, u32) -> i32>,
    pub query_config_attributes: Option<
        unsafe extern "C" fn(Context, u32, *mut i32, *mut i32, *mut ConfigAttribute, *mut c_int) -> i32,
    >,
    pub create_surfaces: Option<unsafe extern "C" fn(Context, c_int, c_int, c_int, c_int, *mut u32) -> i32>,
    pub destroy_surfaces: Option<unsafe extern "C" fn(Context, *mut u32, c_int) -> i32>,
    pub create_context:
        Option<unsafe extern "C" fn(Context, u32, c_int, c_int, c_int, *mut u32, c_int, *mut u32) -> i32>,
    pub destroy_context: Option<unsafe extern "C" fn(Context, u32) -> i32>,
    pub create_buffer:
        Option<unsafe extern "C" fn(Context, u32, u32, u32, u32, *mut c_void, *mut u32) -> i32>,
    pub buffer_set_num_elements: Option<unsafe extern "C" fn(Context, u32, u32) -> i32>,
    pub map_buffer: Option<unsafe extern "C" fn(Context, u32, *mut *mut c_void) -> i32>,
    pub unmap_buffer: Option<unsafe extern "C" fn(Context, u32) -> i32>,
    pub destroy_buffer: Option<unsafe extern "C" fn(Context, u32) -> i32>,
    pub begin_picture: Option<unsafe extern "C" fn(Context, u32, u32) -> i32>,
    pub render_picture: Option<unsafe extern "C" fn(Context, u32, *mut u32, c_int) -> i32>,
    pub end_picture: Option<unsafe extern "C" fn(Context, u32) -> i32>,
    pub sync_surface: Option<unsafe extern "C" fn(Context, u32) -> i32>,
    pub query_surface_status: Option<unsafe extern "C" fn(Context, u32, *mut u32) -> i32>,
    pub query_surface_error: Call,
    pub put_surface: Call,
    pub query_image_formats: Option<unsafe extern "C" fn(Context, *mut ImageFormat, *mut c_int) -> i32>,
    pub create_image:
        Option<unsafe extern "C" fn(Context, *mut ImageFormat, c_int, c_int, *mut ImageDescription) -> i32>,
    pub derive_image: Option<unsafe extern "C" fn(Context, u32, *mut ImageDescription) -> i32>,
    pub destroy_image: Option<unsafe extern "C" fn(Context, u32) -> i32>,
    pub set_image_palette: Option<unsafe extern "C" fn(Context, u32, *mut u8) -> i32>,
    pub get_image: Option<unsafe extern "C" fn(Context, u32, c_int, c_int, u32, u32, u32) -> i32>,
    pub put_image: Option<
        unsafe extern "C" fn(Context, u32, u32, c_int, c_int, u32, u32, c_int, c_int, u32, u32) -> i32,
    >,
    pub query_subpicture_formats:
        Option<unsafe extern "C" fn(Context, *mut ImageFormat, *mut u32, *mut u32) -> i32>,
    pub create_subpicture: Option<unsafe extern "C" fn(Context, u32, *mut u32) -> i32>,
    pub destroy_subpicture: Option<unsafe extern "C" fn(Context, u32) -> i32>,
    pub set_subpicture_image: Option<unsafe extern "C" fn(Context, u32, u32) -> i32>,
    pub set_subpicture_chromakey: Option<unsafe extern "C" fn(Context, u32, u32, u32, u32) -> i32>,
    pub set_subpicture_global_alpha: Option<unsafe extern "C" fn(Context, u32, f32) -> i32>,
    #[allow(clippy::type_complexity)]
    pub associate_subpicture: Option<
        unsafe extern "C" fn(
            Context,
            u32,
            *mut u32,
            c_int,
            i16,
            i16,
            u16,
            u16,
            i16,
            i16,
            u16,
            u16,
            u32,
        ) -> i32,
    >,
    pub deassociate_subpicture: Option<unsafe extern "C" fn(Context, u32, *mut u32, c_int) -> i32>,
    pub query_display_attributes: Option<unsafe extern "C" fn(Context, *mut c_void, *mut c_int) -> i32>,
    pub get_display_attributes: Option<unsafe extern "C" fn(Context, *mut c_void, c_int) -> i32>,
    pub set_display_attributes: Option<unsafe extern "C" fn(Context, *mut c_void, c_int) -> i32>,
    pub buffer_info: Call,
    pub lock_surface: Call,
    pub unlock_surface: Call,
    pub get_surface_attributes: Call,
    pub create_surfaces2: Option<
        unsafe extern "C" fn(Context, u32, u32, u32, *mut u32, u32, *mut SurfaceAttribute, u32) -> i32,
    >,
    pub query_surface_attributes:
        Option<unsafe extern "C" fn(Context, u32, *mut SurfaceAttribute, *mut u32) -> i32>,
    pub acquire_buffer_handle: Option<unsafe extern "C" fn(Context, u32, *mut BufferHandle) -> i32>,
    pub release_buffer_handle: Option<unsafe extern "C" fn(Context, u32) -> i32>,
    pub multi_frame: [Call; 4],
    pub create_buffer2: Call,
    pub query_processing_rate: Call,
    pub export_surface_handle: Option<unsafe extern "C" fn(Context, u32, u32, u32, *mut c_void) -> i32>,
    // What follows came with libva 2.9 and later. An older one has the same room there, reserved.
    pub sync_surface2: Option<unsafe extern "C" fn(Context, u32, u64) -> i32>,
}

const _: () = {
    use std::mem::{offset_of, size_of};
    assert!(size_of::<SurfaceAttribute>() == 24);
    assert!(offset_of!(ModifierList, modifiers) == 8);
    assert!(size_of::<ImageFormat>() == 48);
    assert!(size_of::<ImageDescription>() == 120);
    assert!(offset_of!(ImageDescription, pitches) == 68);
    assert!(size_of::<BufferHandle>() == 40);
    assert!(size_of::<ExportedSurface>() == 312);
    assert!(offset_of!(ExportedSurface, layers) == 84);
    assert!(offset_of!(DriverContext, vendor) == 88);
    assert!(offset_of!(Table, sync_surface) == 19 * 8);
    assert!(offset_of!(Table, query_display_attributes) == 38 * 8);
    assert!(offset_of!(Table, create_surfaces2) == 45 * 8);
    assert!(offset_of!(Table, export_surface_handle) == 55 * 8);
    assert!(offset_of!(Table, sync_surface2) == 56 * 8);
};

// va.h, H.264: the profiles, the flags of a picture, and the structures.
pub const PROFILE_H264_MAIN: i32 = 6;
pub const PROFILE_H264_HIGH: i32 = 7;
pub const PROFILE_H264_CONSTRAINED_BASELINE: i32 = 13;
pub const PROFILE_H264_HIGH10: i32 = 36;
pub const PICTURE_H264_INVALID: u32 = 0x01;
pub const PICTURE_H264_TOP_FIELD: u32 = 0x02;
pub const PICTURE_H264_BOTTOM_FIELD: u32 = 0x04;
pub const PICTURE_H264_SHORT_TERM_REFERENCE: u32 = 0x08;
pub const PICTURE_H264_LONG_TERM_REFERENCE: u32 = 0x10;

readable! {
    pub struct PictureH264 {
        pub surface: u32,
        /// FrameNum, or LongTermFrameIdx for a long-term reference.
        pub frame_idx: u32,
        pub flags: u32,
        pub top_order_count: i32,
        pub bottom_order_count: i32,
        pub reserved: [u32; 4],
    }
    pub struct PictureParametersH264 {
        pub current: PictureH264,
        pub references: [PictureH264; 16],
        pub picture_width_in_mbs_minus1: u16,
        pub picture_height_in_mbs_minus1: u16,
        pub bit_depth_luma_minus8: u8,
        pub bit_depth_chroma_minus8: u8,
        pub num_ref_frames: u8,
        pub seq_fields: u32,
        pub num_slice_groups_minus1: u8,
        pub slice_group_map_type: u8,
        pub slice_group_change_rate_minus1: u16,
        pub pic_init_qp_minus26: i8,
        pub pic_init_qs_minus26: i8,
        pub chroma_qp_index_offset: i8,
        pub second_chroma_qp_index_offset: i8,
        pub pic_fields: u32,
        pub frame_num: u16,
        pub reserved: [u32; 8],
    }
    pub struct MatrixH264 {
        pub list_4x4: [[u8; 16]; 6],
        pub list_8x8: [[u8; 64]; 2],
        pub reserved: [u32; 4],
    }
    pub struct SliceParametersH264 {
        pub slice_data_size: u32,
        pub slice_data_offset: u32,
        pub slice_data_flag: u32,
        pub slice_data_bit_offset: u16,
        pub first_mb_in_slice: u16,
        pub slice_type: u8,
        pub direct_spatial_mv_pred_flag: u8,
        pub num_ref_idx_l0_active_minus1: u8,
        pub num_ref_idx_l1_active_minus1: u8,
        pub cabac_init_idc: u8,
        pub slice_qp_delta: i8,
        pub disable_deblocking_filter_idc: u8,
        pub slice_alpha_c0_offset_div2: i8,
        pub slice_beta_offset_div2: i8,
        pub list_0: [PictureH264; 32],
        pub list_1: [PictureH264; 32],
        pub luma_log2_weight_denom: u8,
        pub chroma_log2_weight_denom: u8,
        pub luma_weight_l0_flag: u8,
        pub luma_weight_l0: [i16; 32],
        pub luma_offset_l0: [i16; 32],
        pub chroma_weight_l0_flag: u8,
        pub chroma_weight_l0: [[i16; 2]; 32],
        pub chroma_offset_l0: [[i16; 2]; 32],
        pub luma_weight_l1_flag: u8,
        pub luma_weight_l1: [i16; 32],
        pub luma_offset_l1: [i16; 32],
        pub chroma_weight_l1_flag: u8,
        pub chroma_weight_l1: [[i16; 2]; 32],
        pub chroma_offset_l1: [[i16; 2]; 32],
        pub reserved: [u32; 4],
    }
}

// As a C compiler gives them (libva 2.22.0).
const _: () = {
    use std::mem::{offset_of, size_of};
    assert!(size_of::<PictureH264>() == 36);
    assert!(size_of::<PictureParametersH264>() == 672);
    assert!(offset_of!(PictureParametersH264, picture_width_in_mbs_minus1) == 612);
    assert!(offset_of!(PictureParametersH264, seq_fields) == 620);
    assert!(offset_of!(PictureParametersH264, pic_init_qp_minus26) == 628);
    assert!(offset_of!(PictureParametersH264, pic_fields) == 632);
    assert!(offset_of!(PictureParametersH264, frame_num) == 636);
    assert!(size_of::<MatrixH264>() == 240);
    assert!(size_of::<SliceParametersH264>() == 3128);
    assert!(offset_of!(SliceParametersH264, slice_data_bit_offset) == 12);
    assert!(offset_of!(SliceParametersH264, slice_type) == 16);
    assert!(offset_of!(SliceParametersH264, list_0) == 28);
    assert!(offset_of!(SliceParametersH264, list_1) == 1180);
    assert!(offset_of!(SliceParametersH264, luma_log2_weight_denom) == 2332);
    assert!(offset_of!(SliceParametersH264, luma_weight_l0) == 2336);
    assert!(offset_of!(SliceParametersH264, chroma_offset_l1) == 2982);
};
