//! Our copies of libva's structures and numbers, held against libva's own headers by a C compiler.
//! `tests/libva` fetches the headers of the version in the base system and runs this.
use std::fmt::Write;
use std::mem::{offset_of, size_of};
use video_translator::border::va_abi::*;
use video_translator::driver::Status;

fn field_size<T, F>(_: fn(T) -> F) -> usize {
    size_of::<F>()
}

/// Lines of C that compile only if each field lies where libva has it, with the same size. Every
/// field of ours must be named. One that stands for several of libva's has its first and last.
macro_rules! same {
    ($out:ident, $ours:ident $is:tt $theirs:literal: $($field:ident $first:literal $($last:literal)?,)*) => {
        let _ = |it: $ours| { let $ours { $($field: _),* } = it; };
        let size = size_of::<$ours>();
        writeln!($out, "_Static_assert(sizeof({0}) {1} {size}, \"{0}: size\");", $theirs, stringify!($is)).unwrap();
        $(
            let last = [$first $(, $last)?];
            let last = last[last.len() - 1];
            let start = offset_of!($ours, $field);
            let end = start + field_size(|it: $ours| it.$field);
            writeln!($out, "_Static_assert(offsetof({0}, {1}) == {start} && offsetof({0}, {last}) + \
                sizeof((({0} *)0)->{last}) == {end}, \"{0}: {1}\");", $theirs, $first).unwrap();
        )*
    };
}

#[test]
#[ignore = "needs libva's headers: tests/libva"]
fn libva_has_the_same_layout() {
    let headers = std::env::var("LIBVA_HEADERS").expect("the folder that holds va/va.h");
    let mut c = String::from("#include <va/va_backend.h>\n#include <va/va_drmcommon.h>\n");
    // H.264's slice groups are fields that libva calls deprecated; they are still in its layout.
    c.push_str("#pragma GCC diagnostic ignored \"-Wdeprecated-declarations\"\n");

    same!(c, PictureHevc == "VAPictureHEVC":
        surface "picture_id", order_count "pic_order_cnt", flags "flags", reserved "va_reserved",);
    same!(c, PictureParametersHevc == "VAPictureParameterBufferHEVC":
        current "CurrPic",
        references "ReferenceFrames",
        pic_width_in_luma_samples "pic_width_in_luma_samples",
        pic_height_in_luma_samples "pic_height_in_luma_samples",
        pic_fields "pic_fields",
        sps_max_dec_pic_buffering_minus1 "sps_max_dec_pic_buffering_minus1",
        bit_depth_luma_minus8 "bit_depth_luma_minus8",
        bit_depth_chroma_minus8 "bit_depth_chroma_minus8",
        pcm_sample_bit_depth_luma_minus1 "pcm_sample_bit_depth_luma_minus1",
        pcm_sample_bit_depth_chroma_minus1 "pcm_sample_bit_depth_chroma_minus1",
        log2_min_luma_coding_block_size_minus3 "log2_min_luma_coding_block_size_minus3",
        log2_diff_max_min_luma_coding_block_size "log2_diff_max_min_luma_coding_block_size",
        log2_min_transform_block_size_minus2 "log2_min_transform_block_size_minus2",
        log2_diff_max_min_transform_block_size "log2_diff_max_min_transform_block_size",
        log2_min_pcm_luma_coding_block_size_minus3 "log2_min_pcm_luma_coding_block_size_minus3",
        log2_diff_max_min_pcm_luma_coding_block_size "log2_diff_max_min_pcm_luma_coding_block_size",
        max_transform_hierarchy_depth_intra "max_transform_hierarchy_depth_intra",
        max_transform_hierarchy_depth_inter "max_transform_hierarchy_depth_inter",
        init_qp_minus26 "init_qp_minus26",
        diff_cu_qp_delta_depth "diff_cu_qp_delta_depth",
        pps_cb_qp_offset "pps_cb_qp_offset",
        pps_cr_qp_offset "pps_cr_qp_offset",
        log2_parallel_merge_level_minus2 "log2_parallel_merge_level_minus2",
        num_tile_columns_minus1 "num_tile_columns_minus1",
        num_tile_rows_minus1 "num_tile_rows_minus1",
        column_width_minus1 "column_width_minus1",
        row_height_minus1 "row_height_minus1",
        slice_parsing_fields "slice_parsing_fields",
        log2_max_pic_order_cnt_lsb_minus4 "log2_max_pic_order_cnt_lsb_minus4",
        num_short_term_ref_pic_sets "num_short_term_ref_pic_sets",
        num_long_term_ref_pic_sps "num_long_term_ref_pic_sps",
        num_ref_idx_l0_default_active_minus1 "num_ref_idx_l0_default_active_minus1",
        num_ref_idx_l1_default_active_minus1 "num_ref_idx_l1_default_active_minus1",
        pps_beta_offset_div2 "pps_beta_offset_div2",
        pps_tc_offset_div2 "pps_tc_offset_div2",
        num_extra_slice_header_bits "num_extra_slice_header_bits",
        st_rps_bits "st_rps_bits",
        reserved "va_reserved",
    );
    same!(c, SliceParametersHevc == "VASliceParameterBufferHEVC":
        slice_data_size "slice_data_size",
        slice_data_offset "slice_data_offset",
        slice_data_flag "slice_data_flag",
        slice_data_byte_offset "slice_data_byte_offset",
        slice_segment_address "slice_segment_address",
        lists "RefPicList",
        flags "LongSliceFlags",
        collocated_ref_idx "collocated_ref_idx",
        num_ref_idx_l0_active_minus1 "num_ref_idx_l0_active_minus1",
        num_ref_idx_l1_active_minus1 "num_ref_idx_l1_active_minus1",
        slice_qp_delta "slice_qp_delta",
        slice_cb_qp_offset "slice_cb_qp_offset",
        slice_cr_qp_offset "slice_cr_qp_offset",
        slice_beta_offset_div2 "slice_beta_offset_div2",
        slice_tc_offset_div2 "slice_tc_offset_div2",
        luma_log2_weight_denom "luma_log2_weight_denom",
        delta_chroma_log2_weight_denom "delta_chroma_log2_weight_denom",
        delta_luma_weight_l0 "delta_luma_weight_l0",
        luma_offset_l0 "luma_offset_l0",
        delta_chroma_weight_l0 "delta_chroma_weight_l0",
        chroma_offset_l0 "ChromaOffsetL0",
        delta_luma_weight_l1 "delta_luma_weight_l1",
        luma_offset_l1 "luma_offset_l1",
        delta_chroma_weight_l1 "delta_chroma_weight_l1",
        chroma_offset_l1 "ChromaOffsetL1",
        five_minus_max_num_merge_cand "five_minus_max_num_merge_cand",
        num_entry_point_offsets "num_entry_point_offsets",
        entry_offset_to_subset_array "entry_offset_to_subset_array",
        slice_data_num_emu_prevn_bytes "slice_data_num_emu_prevn_bytes",
        reserved "va_reserved",
    );
    same!(c, MatrixHevc == "VAIQMatrixBufferHEVC":
        list_4x4 "ScalingList4x4", list_8x8 "ScalingList8x8", list_16x16 "ScalingList16x16",
        list_32x32 "ScalingList32x32", dc_16x16 "ScalingListDC16x16", dc_32x32 "ScalingListDC32x32",
        reserved "va_reserved",
    );

    same!(c, PictureH264 == "VAPictureH264":
        surface "picture_id", frame_idx "frame_idx", flags "flags",
        top_order_count "TopFieldOrderCnt", bottom_order_count "BottomFieldOrderCnt",
        reserved "va_reserved",
    );
    same!(c, PictureParametersH264 == "VAPictureParameterBufferH264":
        current "CurrPic",
        references "ReferenceFrames",
        picture_width_in_mbs_minus1 "picture_width_in_mbs_minus1",
        picture_height_in_mbs_minus1 "picture_height_in_mbs_minus1",
        bit_depth_luma_minus8 "bit_depth_luma_minus8",
        bit_depth_chroma_minus8 "bit_depth_chroma_minus8",
        num_ref_frames "num_ref_frames",
        seq_fields "seq_fields",
        num_slice_groups_minus1 "num_slice_groups_minus1",
        slice_group_map_type "slice_group_map_type",
        slice_group_change_rate_minus1 "slice_group_change_rate_minus1",
        pic_init_qp_minus26 "pic_init_qp_minus26",
        pic_init_qs_minus26 "pic_init_qs_minus26",
        chroma_qp_index_offset "chroma_qp_index_offset",
        second_chroma_qp_index_offset "second_chroma_qp_index_offset",
        pic_fields "pic_fields",
        frame_num "frame_num",
        reserved "va_reserved",
    );
    same!(c, MatrixH264 == "VAIQMatrixBufferH264":
        list_4x4 "ScalingList4x4", list_8x8 "ScalingList8x8", reserved "va_reserved",);
    same!(c, SliceParametersH264 == "VASliceParameterBufferH264":
        slice_data_size "slice_data_size",
        slice_data_offset "slice_data_offset",
        slice_data_flag "slice_data_flag",
        slice_data_bit_offset "slice_data_bit_offset",
        first_mb_in_slice "first_mb_in_slice",
        slice_type "slice_type",
        direct_spatial_mv_pred_flag "direct_spatial_mv_pred_flag",
        num_ref_idx_l0_active_minus1 "num_ref_idx_l0_active_minus1",
        num_ref_idx_l1_active_minus1 "num_ref_idx_l1_active_minus1",
        cabac_init_idc "cabac_init_idc",
        slice_qp_delta "slice_qp_delta",
        disable_deblocking_filter_idc "disable_deblocking_filter_idc",
        slice_alpha_c0_offset_div2 "slice_alpha_c0_offset_div2",
        slice_beta_offset_div2 "slice_beta_offset_div2",
        list_0 "RefPicList0",
        list_1 "RefPicList1",
        luma_log2_weight_denom "luma_log2_weight_denom",
        chroma_log2_weight_denom "chroma_log2_weight_denom",
        luma_weight_l0_flag "luma_weight_l0_flag",
        luma_weight_l0 "luma_weight_l0",
        luma_offset_l0 "luma_offset_l0",
        chroma_weight_l0_flag "chroma_weight_l0_flag",
        chroma_weight_l0 "chroma_weight_l0",
        chroma_offset_l0 "chroma_offset_l0",
        luma_weight_l1_flag "luma_weight_l1_flag",
        luma_weight_l1 "luma_weight_l1",
        luma_offset_l1 "luma_offset_l1",
        chroma_weight_l1_flag "chroma_weight_l1_flag",
        chroma_weight_l1 "chroma_weight_l1",
        chroma_offset_l1 "chroma_offset_l1",
        reserved "va_reserved",
    );

    same!(c, ConfigAttribute == "VAConfigAttrib": kind "type", value "value",);
    // Its value is a structure with a kind, and room for a pointer.
    writeln!(c, "typedef VASurfaceAttrib Attribute;").unwrap();
    let _ = |it: SurfaceAttribute| {
        let SurfaceAttribute {
            kind: _,
            flags: _,
            value_kind: _,
            gap: _,
            value: _,
        } = it;
    };
    for (field, at) in [
        ("type", offset_of!(SurfaceAttribute, kind)),
        ("flags", offset_of!(SurfaceAttribute, flags)),
        ("value.type", offset_of!(SurfaceAttribute, value_kind)),
        ("value.value", offset_of!(SurfaceAttribute, value)),
    ] {
        writeln!(
            c,
            "_Static_assert(offsetof(Attribute, {field}) == {at}, \"VASurfaceAttrib: {field}\");"
        )
        .unwrap();
    }
    let size = size_of::<SurfaceAttribute>();
    writeln!(
        c,
        "_Static_assert(sizeof(Attribute) == {size}, \"VASurfaceAttrib: size\");"
    )
    .unwrap();
    same!(c, ImageFormat == "VAImageFormat":
        fourcc "fourcc", byte_order "byte_order", bits_per_pixel "bits_per_pixel",
        others "depth" "alpha_mask", reserved "va_reserved",
    );
    same!(c, ImageDescription == "VAImage":
        id "image_id", format "format", buffer "buf", width "width", height "height", size "data_size",
        planes "num_planes", pitches "pitches", offsets "offsets",
        palette "num_palette_entries" "component_order", reserved "va_reserved",
    );
    same!(c, BufferHandle == "VABufferInfo":
        handle "handle", kind "type", memory "mem_type", size "mem_size", reserved "va_reserved",);
    // The structures inside it have no names of their own in C.
    writeln!(c, "static VADRMPRIMESurfaceDescriptor *surface;").unwrap();
    writeln!(c, "typedef __typeof__(surface->objects[0]) Object;").unwrap();
    writeln!(c, "typedef __typeof__(surface->layers[0]) Layer;").unwrap();
    same!(c, ExportedObject == "Object": file "fd", size "size", modifier "drm_format_modifier",);
    same!(c, ExportedLayer == "Layer":
        format "drm_format", planes "num_planes", objects "object_index", offsets "offset",
        pitches "pitch",
    );
    let _ = |it: ExportedSurface| it.gap;
    writeln!(c, "struct Exported {{ VADRMPRIMESurfaceDescriptor it; }};").unwrap();
    for (field, at) in [
        ("fourcc", offset_of!(ExportedSurface, fourcc)),
        ("width", offset_of!(ExportedSurface, width)),
        ("height", offset_of!(ExportedSurface, height)),
        ("num_objects", offset_of!(ExportedSurface, object_count)),
        ("objects", offset_of!(ExportedSurface, objects)),
        ("num_layers", offset_of!(ExportedSurface, layer_count)),
        ("layers", offset_of!(ExportedSurface, layers)),
    ] {
        writeln!(
            c,
            "_Static_assert(offsetof(struct Exported, it.{field}) == {at}, \"exported: {field}\");"
        )
        .unwrap();
    }
    let size = size_of::<ExportedSurface>();
    writeln!(
        c,
        "_Static_assert(sizeof(struct Exported) == {size}, \"exported: size\");"
    )
    .unwrap();

    // Both go on in libva's headers, so ours are shorter.
    same!(c, DriverContext >= "struct VADriverContext":
        data "pDriverData", table "vtable", other_tables "vtable_glx" "vtable_tpi",
        native_display "native_dpy", x11_screen "x11_screen", version_major "version_major",
        version_minor "version_minor", max_profiles "max_profiles", max_entrypoints "max_entrypoints",
        max_attributes "max_attributes", max_image_formats "max_image_formats",
        max_subpicture_formats "max_subpic_formats", max_display_attributes "max_display_attributes",
        vendor "str_vendor",
    );
    same!(c, Table >= "struct VADriverVTable":
        terminate "vaTerminate",
        query_config_profiles "vaQueryConfigProfiles",
        query_config_entrypoints "vaQueryConfigEntrypoints",
        get_config_attributes "vaGetConfigAttributes",
        create_config "vaCreateConfig",
        destroy_config "vaDestroyConfig",
        query_config_attributes "vaQueryConfigAttributes",
        create_surfaces "vaCreateSurfaces",
        destroy_surfaces "vaDestroySurfaces",
        create_context "vaCreateContext",
        destroy_context "vaDestroyContext",
        create_buffer "vaCreateBuffer",
        buffer_set_num_elements "vaBufferSetNumElements",
        map_buffer "vaMapBuffer",
        unmap_buffer "vaUnmapBuffer",
        destroy_buffer "vaDestroyBuffer",
        begin_picture "vaBeginPicture",
        render_picture "vaRenderPicture",
        end_picture "vaEndPicture",
        sync_surface "vaSyncSurface",
        query_surface_status "vaQuerySurfaceStatus",
        query_surface_error "vaQuerySurfaceError",
        put_surface "vaPutSurface",
        query_image_formats "vaQueryImageFormats",
        create_image "vaCreateImage",
        derive_image "vaDeriveImage",
        destroy_image "vaDestroyImage",
        set_image_palette "vaSetImagePalette",
        get_image "vaGetImage",
        put_image "vaPutImage",
        query_subpicture_formats "vaQuerySubpictureFormats",
        create_subpicture "vaCreateSubpicture",
        destroy_subpicture "vaDestroySubpicture",
        set_subpicture_image "vaSetSubpictureImage",
        set_subpicture_chromakey "vaSetSubpictureChromakey",
        set_subpicture_global_alpha "vaSetSubpictureGlobalAlpha",
        associate_subpicture "vaAssociateSubpicture",
        deassociate_subpicture "vaDeassociateSubpicture",
        query_display_attributes "vaQueryDisplayAttributes",
        get_display_attributes "vaGetDisplayAttributes",
        set_display_attributes "vaSetDisplayAttributes",
        buffer_info "vaBufferInfo",
        lock_surface "vaLockSurface",
        unlock_surface "vaUnlockSurface",
        get_surface_attributes "vaGetSurfaceAttributes",
        create_surfaces2 "vaCreateSurfaces2",
        query_surface_attributes "vaQuerySurfaceAttributes",
        acquire_buffer_handle "vaAcquireBufferHandle",
        release_buffer_handle "vaReleaseBufferHandle",
        multi_frame "vaCreateMFContext" "vaMFSubmit",
        create_buffer2 "vaCreateBuffer2",
        query_processing_rate "vaQueryProcessingRate",
        export_surface_handle "vaExportSurfaceHandle",
        sync_surface2 "vaSyncSurface2",
    );

    for (name, ours) in [
        ("VAProfileHEVCMain", PROFILE_HEVC_MAIN as u32),
        ("VAProfileHEVCMain10", PROFILE_HEVC_MAIN10 as u32),
        ("VA_PICTURE_HEVC_INVALID", PICTURE_HEVC_INVALID),
        ("VA_PICTURE_HEVC_FIELD_PIC", PICTURE_HEVC_FIELD_PIC),
        ("VA_PICTURE_HEVC_BOTTOM_FIELD", PICTURE_HEVC_BOTTOM_FIELD),
        (
            "VA_PICTURE_HEVC_LONG_TERM_REFERENCE",
            PICTURE_HEVC_LONG_TERM_REFERENCE,
        ),
        (
            "VA_PICTURE_HEVC_RPS_ST_CURR_BEFORE",
            PICTURE_HEVC_RPS_ST_CURR_BEFORE,
        ),
        (
            "VA_PICTURE_HEVC_RPS_ST_CURR_AFTER",
            PICTURE_HEVC_RPS_ST_CURR_AFTER,
        ),
        ("VA_PICTURE_HEVC_RPS_LT_CURR", PICTURE_HEVC_RPS_LT_CURR),
        ("VAProfileH264Main", PROFILE_H264_MAIN as u32),
        ("VAProfileH264High", PROFILE_H264_HIGH as u32),
        (
            "VAProfileH264ConstrainedBaseline",
            PROFILE_H264_CONSTRAINED_BASELINE as u32,
        ),
        ("VAProfileH264High10", PROFILE_H264_HIGH10 as u32),
        ("VA_PICTURE_H264_INVALID", PICTURE_H264_INVALID),
        ("VA_PICTURE_H264_TOP_FIELD", PICTURE_H264_TOP_FIELD),
        ("VA_PICTURE_H264_BOTTOM_FIELD", PICTURE_H264_BOTTOM_FIELD),
        (
            "VA_PICTURE_H264_SHORT_TERM_REFERENCE",
            PICTURE_H264_SHORT_TERM_REFERENCE,
        ),
        (
            "VA_PICTURE_H264_LONG_TERM_REFERENCE",
            PICTURE_H264_LONG_TERM_REFERENCE,
        ),
        ("VA_INVALID_SURFACE", INVALID_SURFACE),
        ("VA_SLICE_DATA_FLAG_ALL", SLICE_DATA_FLAG_ALL),
        ("VAEntrypointVLD", ENTRYPOINT_DECODE as u32),
        ("VA_ATTRIB_NOT_SUPPORTED", ATTRIBUTE_NOT_SUPPORTED),
        ("VAConfigAttribRTFormat", CONFIG_RT_FORMAT),
        ("VAConfigAttribDecSliceMode", CONFIG_SLICE_MODE),
        ("VAConfigAttribMaxPictureWidth", CONFIG_MOST_WIDTH),
        ("VAConfigAttribMaxPictureHeight", CONFIG_MOST_HEIGHT),
        ("VA_DEC_SLICE_MODE_NORMAL", SLICE_MODE_NORMAL),
        ("VA_RT_FORMAT_YUV420", RT_YUV420),
        ("VA_RT_FORMAT_YUV420_10", RT_YUV420_10),
        ("VASurfaceAttribPixelFormat", SURFACE_PIXEL_FORMAT),
        ("VASurfaceAttribMinWidth", SURFACE_LEAST_WIDTH),
        ("VASurfaceAttribMaxWidth", SURFACE_MOST_WIDTH),
        ("VASurfaceAttribMinHeight", SURFACE_LEAST_HEIGHT),
        ("VASurfaceAttribMaxHeight", SURFACE_MOST_HEIGHT),
        ("VASurfaceAttribMemoryType", SURFACE_MEMORY_TYPE),
        ("VASurfaceAttribExternalBufferDescriptor", SURFACE_EXTERNAL_MEMORY),
        ("VASurfaceAttribDRMFormatModifiers", SURFACE_MODIFIERS),
        ("VA_SURFACE_ATTRIB_GETTABLE", SURFACE_GETTABLE),
        ("VA_SURFACE_ATTRIB_SETTABLE", SURFACE_SETTABLE),
        ("VAGenericValueTypeInteger", VALUE_NUMBER),
        ("VA_SURFACE_ATTRIB_MEM_TYPE_VA", MEMORY_VA),
        ("VA_SURFACE_ATTRIB_MEM_TYPE_DRM_PRIME", MEMORY_DRM_PRIME),
        ("VA_SURFACE_ATTRIB_MEM_TYPE_DRM_PRIME_2", MEMORY_DRM_PRIME_2),
        ("VA_EXPORT_SURFACE_COMPOSED_LAYERS", EXPORT_COMPOSED_LAYERS),
        ("VA_LSB_FIRST", LOWEST_BYTE_FIRST),
        ("VASurfaceRendering", SURFACE_RENDERING),
        ("VASurfaceReady", SURFACE_READY),
        ("VAImageBufferType", IMAGE_BUFFER),
        ("VA_STATUS_ERROR_OPERATION_FAILED", Status::OperationFailed as u32),
        (
            "VA_STATUS_ERROR_ALLOCATION_FAILED",
            Status::AllocationFailed as u32,
        ),
        ("VA_STATUS_ERROR_INVALID_CONFIG", Status::InvalidConfig as u32),
        ("VA_STATUS_ERROR_INVALID_CONTEXT", Status::InvalidContext as u32),
        ("VA_STATUS_ERROR_INVALID_SURFACE", Status::InvalidSurface as u32),
        ("VA_STATUS_ERROR_INVALID_BUFFER", Status::InvalidBuffer as u32),
        ("VA_STATUS_ERROR_INVALID_IMAGE", Status::InvalidImage as u32),
        (
            "VA_STATUS_ERROR_ATTR_NOT_SUPPORTED",
            Status::AttributeNotSupported as u32,
        ),
        ("VA_STATUS_ERROR_MAX_NUM_EXCEEDED", Status::MaxNumExceeded as u32),
        (
            "VA_STATUS_ERROR_UNSUPPORTED_PROFILE",
            Status::UnsupportedProfile as u32,
        ),
        (
            "VA_STATUS_ERROR_UNSUPPORTED_ENTRYPOINT",
            Status::UnsupportedEntrypoint as u32,
        ),
        (
            "VA_STATUS_ERROR_UNSUPPORTED_RT_FORMAT",
            Status::UnsupportedFormat as u32,
        ),
        (
            "VA_STATUS_ERROR_INVALID_PARAMETER",
            Status::InvalidParameter as u32,
        ),
        (
            "VA_STATUS_ERROR_RESOLUTION_NOT_SUPPORTED",
            Status::ResolutionNotSupported as u32,
        ),
        ("VA_STATUS_ERROR_UNIMPLEMENTED", Status::Unimplemented as u32),
        (
            "VA_STATUS_ERROR_INVALID_IMAGE_FORMAT",
            Status::InvalidImageFormat as u32,
        ),
        ("VA_STATUS_ERROR_DECODING_ERROR", Status::DecodingError as u32),
        (
            "VA_STATUS_ERROR_UNSUPPORTED_MEMORY_TYPE",
            Status::UnsupportedMemory as u32,
        ),
        ("VA_STATUS_ERROR_TIMEDOUT", Status::TimedOut as u32),
    ] {
        writeln!(c, "_Static_assert((unsigned)({name}) == {ours}u, \"{name}\");").unwrap();
    }

    let source = std::path::Path::new(env!("CARGO_TARGET_TMPDIR")).join("libva_layout.c");
    std::fs::write(&source, &c).unwrap();
    let answer = std::process::Command::new("cc")
        .args([
            "-std=gnu11",
            "-Wall",
            "-Werror",
            "-Wno-unused",
            "-fsyntax-only",
            "-I",
            &headers,
        ])
        .arg(&source)
        .output()
        .expect("a C compiler");
    let said = String::from_utf8_lossy(&answer.stderr);
    assert!(answer.status.success(), "{said}");
    println!(
        "{} places and numbers are the same",
        c.matches("_Static_assert").count()
    );
}
