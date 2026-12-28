//! Our copies of the kernel's structures and numbers (src/border/kernel_abi.rs), held against the
//! kernel's own public headers by a C compiler: `tests/kernel`.
mod layout;

use layout::same;
use std::fmt::Write;
use video_translator::border::kernel_abi::*;

// The numbers have several types, and some are u64 already.
#[allow(clippy::unnecessary_cast)]
#[test]
#[ignore = "needs the kernel's public headers: tests/kernel"]
fn the_kernel_has_the_same_layout() {
    let mut c = String::from(
        "#include <stddef.h>\n#include <linux/videodev2.h>\n#include <linux/media.h>\n#include <linux/dma-buf.h>\n",
    );
    same!(c, HevcSps == "struct v4l2_ctrl_hevc_sps":
        video_parameter_set_id "video_parameter_set_id",
        seq_parameter_set_id "seq_parameter_set_id",
        pic_width_in_luma_samples "pic_width_in_luma_samples",
        pic_height_in_luma_samples "pic_height_in_luma_samples",
        bit_depth_luma_minus8 "bit_depth_luma_minus8",
        bit_depth_chroma_minus8 "bit_depth_chroma_minus8",
        log2_max_pic_order_cnt_lsb_minus4 "log2_max_pic_order_cnt_lsb_minus4",
        sps_max_dec_pic_buffering_minus1 "sps_max_dec_pic_buffering_minus1",
        sps_max_num_reorder_pics "sps_max_num_reorder_pics",
        sps_max_latency_increase_plus1 "sps_max_latency_increase_plus1",
        log2_min_luma_coding_block_size_minus3 "log2_min_luma_coding_block_size_minus3",
        log2_diff_max_min_luma_coding_block_size "log2_diff_max_min_luma_coding_block_size",
        log2_min_luma_transform_block_size_minus2 "log2_min_luma_transform_block_size_minus2",
        log2_diff_max_min_luma_transform_block_size "log2_diff_max_min_luma_transform_block_size",
        max_transform_hierarchy_depth_inter "max_transform_hierarchy_depth_inter",
        max_transform_hierarchy_depth_intra "max_transform_hierarchy_depth_intra",
        pcm_sample_bit_depth_luma_minus1 "pcm_sample_bit_depth_luma_minus1",
        pcm_sample_bit_depth_chroma_minus1 "pcm_sample_bit_depth_chroma_minus1",
        log2_min_pcm_luma_coding_block_size_minus3 "log2_min_pcm_luma_coding_block_size_minus3",
        log2_diff_max_min_pcm_luma_coding_block_size "log2_diff_max_min_pcm_luma_coding_block_size",
        num_short_term_ref_pic_sets "num_short_term_ref_pic_sets",
        num_long_term_ref_pics_sps "num_long_term_ref_pics_sps",
        chroma_format_idc "chroma_format_idc",
        sps_max_sub_layers_minus1 "sps_max_sub_layers_minus1",
        reserved "reserved",
        flags "flags",
    );
    same!(c, HevcPps == "struct v4l2_ctrl_hevc_pps":
        pic_parameter_set_id "pic_parameter_set_id",
        num_extra_slice_header_bits "num_extra_slice_header_bits",
        num_ref_idx_l0_default_active_minus1 "num_ref_idx_l0_default_active_minus1",
        num_ref_idx_l1_default_active_minus1 "num_ref_idx_l1_default_active_minus1",
        init_qp_minus26 "init_qp_minus26",
        diff_cu_qp_delta_depth "diff_cu_qp_delta_depth",
        pps_cb_qp_offset "pps_cb_qp_offset",
        pps_cr_qp_offset "pps_cr_qp_offset",
        num_tile_columns_minus1 "num_tile_columns_minus1",
        num_tile_rows_minus1 "num_tile_rows_minus1",
        column_width_minus1 "column_width_minus1",
        row_height_minus1 "row_height_minus1",
        pps_beta_offset_div2 "pps_beta_offset_div2",
        pps_tc_offset_div2 "pps_tc_offset_div2",
        log2_parallel_merge_level_minus2 "log2_parallel_merge_level_minus2",
        reserved "reserved",
        flags "flags",
    );
    same!(c, HevcDpbEntry == "struct v4l2_hevc_dpb_entry":
        timestamp "timestamp",
        flags "flags",
        field_pic "field_pic",
        reserved "reserved",
        pic_order_cnt_val "pic_order_cnt_val",
    );
    same!(c, HevcWeights == "struct v4l2_hevc_pred_weight_table":
        delta_luma_weight_l0 "delta_luma_weight_l0",
        luma_offset_l0 "luma_offset_l0",
        delta_chroma_weight_l0 "delta_chroma_weight_l0",
        chroma_offset_l0 "chroma_offset_l0",
        delta_luma_weight_l1 "delta_luma_weight_l1",
        luma_offset_l1 "luma_offset_l1",
        delta_chroma_weight_l1 "delta_chroma_weight_l1",
        chroma_offset_l1 "chroma_offset_l1",
        luma_log2_weight_denom "luma_log2_weight_denom",
        delta_chroma_log2_weight_denom "delta_chroma_log2_weight_denom",
    );
    same!(c, HevcSliceParams == "struct v4l2_ctrl_hevc_slice_params":
        bit_size "bit_size",
        data_byte_offset "data_byte_offset",
        num_entry_point_offsets "num_entry_point_offsets",
        nal_unit_type "nal_unit_type",
        nuh_temporal_id_plus1 "nuh_temporal_id_plus1",
        slice_type "slice_type",
        colour_plane_id "colour_plane_id",
        slice_pic_order_cnt "slice_pic_order_cnt",
        num_ref_idx_l0_active_minus1 "num_ref_idx_l0_active_minus1",
        num_ref_idx_l1_active_minus1 "num_ref_idx_l1_active_minus1",
        collocated_ref_idx "collocated_ref_idx",
        five_minus_max_num_merge_cand "five_minus_max_num_merge_cand",
        slice_qp_delta "slice_qp_delta",
        slice_cb_qp_offset "slice_cb_qp_offset",
        slice_cr_qp_offset "slice_cr_qp_offset",
        slice_act_y_qp_offset "slice_act_y_qp_offset",
        slice_act_cb_qp_offset "slice_act_cb_qp_offset",
        slice_act_cr_qp_offset "slice_act_cr_qp_offset",
        slice_beta_offset_div2 "slice_beta_offset_div2",
        slice_tc_offset_div2 "slice_tc_offset_div2",
        pic_struct "pic_struct",
        reserved0 "reserved0",
        slice_segment_addr "slice_segment_addr",
        ref_idx_l0 "ref_idx_l0",
        ref_idx_l1 "ref_idx_l1",
        short_term_ref_pic_set_size "short_term_ref_pic_set_size",
        long_term_ref_pic_set_size "long_term_ref_pic_set_size",
        weights "pred_weight_table",
        reserved1 "reserved1",
        flags "flags",
    );
    same!(c, HevcDecodeParams == "struct v4l2_ctrl_hevc_decode_params":
        pic_order_cnt_val "pic_order_cnt_val",
        short_term_ref_pic_set_size "short_term_ref_pic_set_size",
        long_term_ref_pic_set_size "long_term_ref_pic_set_size",
        num_active_dpb_entries "num_active_dpb_entries",
        num_poc_st_curr_before "num_poc_st_curr_before",
        num_poc_st_curr_after "num_poc_st_curr_after",
        num_poc_lt_curr "num_poc_lt_curr",
        poc_st_curr_before "poc_st_curr_before",
        poc_st_curr_after "poc_st_curr_after",
        poc_lt_curr "poc_lt_curr",
        num_delta_pocs_of_ref_rps_idx "num_delta_pocs_of_ref_rps_idx",
        reserved "reserved",
        dpb "dpb",
        flags "flags",
    );
    same!(c, HevcScalingMatrix == "struct v4l2_ctrl_hevc_scaling_matrix":
        list_4x4 "scaling_list_4x4",
        list_8x8 "scaling_list_8x8",
        list_16x16 "scaling_list_16x16",
        list_32x32 "scaling_list_32x32",
        dc_16x16 "scaling_list_dc_coef_16x16",
        dc_32x32 "scaling_list_dc_coef_32x32",
    );
    same!(c, H264Sps == "struct v4l2_ctrl_h264_sps":
        profile_idc "profile_idc",
        constraint_set_flags "constraint_set_flags",
        level_idc "level_idc",
        seq_parameter_set_id "seq_parameter_set_id",
        chroma_format_idc "chroma_format_idc",
        bit_depth_luma_minus8 "bit_depth_luma_minus8",
        bit_depth_chroma_minus8 "bit_depth_chroma_minus8",
        log2_max_frame_num_minus4 "log2_max_frame_num_minus4",
        pic_order_cnt_type "pic_order_cnt_type",
        log2_max_pic_order_cnt_lsb_minus4 "log2_max_pic_order_cnt_lsb_minus4",
        max_num_ref_frames "max_num_ref_frames",
        num_ref_frames_in_pic_order_cnt_cycle "num_ref_frames_in_pic_order_cnt_cycle",
        offset_for_ref_frame "offset_for_ref_frame",
        offset_for_non_ref_pic "offset_for_non_ref_pic",
        offset_for_top_to_bottom_field "offset_for_top_to_bottom_field",
        pic_width_in_mbs_minus1 "pic_width_in_mbs_minus1",
        pic_height_in_map_units_minus1 "pic_height_in_map_units_minus1",
        flags "flags",
    );
    same!(c, H264Pps == "struct v4l2_ctrl_h264_pps":
        pic_parameter_set_id "pic_parameter_set_id",
        seq_parameter_set_id "seq_parameter_set_id",
        num_slice_groups_minus1 "num_slice_groups_minus1",
        num_ref_idx_l0_default_active_minus1 "num_ref_idx_l0_default_active_minus1",
        num_ref_idx_l1_default_active_minus1 "num_ref_idx_l1_default_active_minus1",
        weighted_bipred_idc "weighted_bipred_idc",
        pic_init_qp_minus26 "pic_init_qp_minus26",
        pic_init_qs_minus26 "pic_init_qs_minus26",
        chroma_qp_index_offset "chroma_qp_index_offset",
        second_chroma_qp_index_offset "second_chroma_qp_index_offset",
        flags "flags",
    );
    same!(c, H264ScalingMatrix == "struct v4l2_ctrl_h264_scaling_matrix":
        list_4x4 "scaling_list_4x4",
        list_8x8 "scaling_list_8x8",
    );
    same!(c, H264Weights == "struct v4l2_h264_weight_factors":
        luma_weight "luma_weight",
        luma_offset "luma_offset",
        chroma_weight "chroma_weight",
        chroma_offset "chroma_offset",
    );
    same!(c, H264PredWeights == "struct v4l2_ctrl_h264_pred_weights":
        luma_log2_weight_denom "luma_log2_weight_denom",
        chroma_log2_weight_denom "chroma_log2_weight_denom",
        weight_factors "weight_factors",
    );
    same!(c, H264Reference == "struct v4l2_h264_reference":
        fields "fields",
        index "index",
    );
    same!(c, H264SliceParams == "struct v4l2_ctrl_h264_slice_params":
        header_bit_size "header_bit_size",
        first_mb_in_slice "first_mb_in_slice",
        slice_type "slice_type",
        colour_plane_id "colour_plane_id",
        redundant_pic_cnt "redundant_pic_cnt",
        cabac_init_idc "cabac_init_idc",
        slice_qp_delta "slice_qp_delta",
        slice_qs_delta "slice_qs_delta",
        disable_deblocking_filter_idc "disable_deblocking_filter_idc",
        slice_alpha_c0_offset_div2 "slice_alpha_c0_offset_div2",
        slice_beta_offset_div2 "slice_beta_offset_div2",
        num_ref_idx_l0_active_minus1 "num_ref_idx_l0_active_minus1",
        num_ref_idx_l1_active_minus1 "num_ref_idx_l1_active_minus1",
        reserved "reserved",
        ref_pic_list0 "ref_pic_list0",
        ref_pic_list1 "ref_pic_list1",
        flags "flags",
    );
    same!(c, H264DpbEntry == "struct v4l2_h264_dpb_entry":
        reference_ts "reference_ts",
        pic_num "pic_num",
        frame_num "frame_num",
        fields "fields",
        reserved "reserved",
        top_field_order_cnt "top_field_order_cnt",
        bottom_field_order_cnt "bottom_field_order_cnt",
        flags "flags",
    );
    same!(c, H264DecodeParams == "struct v4l2_ctrl_h264_decode_params":
        dpb "dpb",
        nal_ref_idc "nal_ref_idc",
        frame_num "frame_num",
        top_field_order_cnt "top_field_order_cnt",
        bottom_field_order_cnt "bottom_field_order_cnt",
        idr_pic_id "idr_pic_id",
        pic_order_cnt_lsb "pic_order_cnt_lsb",
        delta_pic_order_cnt_bottom "delta_pic_order_cnt_bottom",
        delta_pic_order_cnt0 "delta_pic_order_cnt0",
        delta_pic_order_cnt1 "delta_pic_order_cnt1",
        dec_ref_pic_marking_bit_size "dec_ref_pic_marking_bit_size",
        pic_order_cnt_bit_size "pic_order_cnt_bit_size",
        slice_group_change_cycle "slice_group_change_cycle",
        reserved "reserved",
        flags "flags",
    );
    same!(c, Capability == "struct v4l2_capability":
        driver "driver",
        card "card",
        bus "bus_info",
        version "version",
        capabilities "capabilities",
        device_caps "device_caps",
        reserved "reserved",
    );
    same!(c, FormatDescription == "struct v4l2_fmtdesc":
        index "index",
        kind "type",
        flags "flags",
        description "description",
        pixel_format "pixelformat",
        bus_code "mbus_code",
        reserved "reserved",
    );
    same!(c, PictureFormat == "struct v4l2_format":
        kind "type",
        body "fmt",
        ; gap
    );
    same!(c, OnePlane == "struct v4l2_pix_format":
        width "width",
        height "height",
        pixel_format "pixelformat",
        field "field",
        bytes_per_line "bytesperline",
        size "sizeimage",
        others "colorspace" "xfer_func",
    );
    same!(c, ManyPlanes == "struct v4l2_pix_format_mplane":
        width "width",
        height "height",
        pixel_format "pixelformat",
        field "field",
        colour_space "colorspace",
        planes "plane_fmt",
        plane_count "num_planes",
        others "flags" "reserved",
    );
    same!(c, RequestBuffers == "struct v4l2_requestbuffers":
        count "count",
        kind "type",
        memory "memory",
        capabilities "capabilities",
        flags "flags",
        reserved "reserved",
    );
    same!(c, Buffer == "struct v4l2_buffer":
        index "index",
        kind "type",
        used "bytesused",
        flags "flags",
        field "field",
        seconds "timestamp.tv_sec",
        microseconds "timestamp.tv_usec",
        timecode "timecode",
        sequence "sequence",
        memory "memory",
        place "m",
        length "length",
        reserved "reserved2",
        request "request_fd",
        ; gap gap_at_end
    );
    same!(c, Plane == "struct v4l2_plane":
        used "bytesused",
        length "length",
        place "m",
        data_offset "data_offset",
        reserved "reserved",
    );
    same!(c, ExportBuffer == "struct v4l2_exportbuffer":
        kind "type",
        index "index",
        plane "plane",
        flags "flags",
        file "fd",
        reserved "reserved",
    );
    same!(c, ExtControl == "struct v4l2_ext_control":
        id "id",
        size "size",
        reserved "reserved2",
        value "value64",
    );
    same!(c, ExtControls == "struct v4l2_ext_controls":
        which "which",
        count "count",
        error_index "error_idx",
        request "request_fd",
        reserved "reserved",
        controls "controls",
        ; gap
    );
    same!(c, QueryExtControl == "struct v4l2_query_ext_ctrl":
        id "id",
        kind "type",
        name "name",
        minimum "minimum",
        maximum "maximum",
        step "step",
        default "default_value",
        flags "flags",
        element_size "elem_size",
        elements "elems",
        dimensions "nr_of_dims",
        sizes "dims",
        reserved "reserved",
    );
    same!(c, QueryMenu == "struct v4l2_querymenu":
        id "id",
        index "index",
        name "name",
        reserved "reserved",
    );
    // Of each plane: the size, the bytes in a line, and what is reserved.
    writeln!(
        c,
        "_Static_assert(offsetof(struct v4l2_plane_pix_format, sizeimage) == 0 && \\\n\
         offsetof(struct v4l2_plane_pix_format, bytesperline) == 4, \"planes\");"
    )
    .unwrap();

    for (name, ours) in [
        ("V4L2_CID_STATELESS_HEVC_SPS", HEVC_SPS as u64),
        ("V4L2_CID_STATELESS_HEVC_PPS", HEVC_PPS as u64),
        ("V4L2_CID_STATELESS_HEVC_SLICE_PARAMS", HEVC_SLICE_PARAMS as u64),
        (
            "V4L2_CID_STATELESS_HEVC_SCALING_MATRIX",
            HEVC_SCALING_MATRIX as u64,
        ),
        ("V4L2_CID_STATELESS_HEVC_DECODE_PARAMS", HEVC_DECODE_PARAMS as u64),
        ("V4L2_CID_STATELESS_HEVC_DECODE_MODE", HEVC_DECODE_MODE as u64),
        ("V4L2_CID_STATELESS_HEVC_START_CODE", HEVC_START_CODE as u64),
        (
            "V4L2_CID_STATELESS_HEVC_ENTRY_POINT_OFFSETS",
            HEVC_ENTRY_POINT_OFFSETS as u64,
        ),
        ("V4L2_CID_MPEG_VIDEO_HEVC_PROFILE", HEVC_PROFILE as u64),
        ("V4L2_MPEG_VIDEO_HEVC_PROFILE_MAIN", HEVC_PROFILE_MAIN as u64),
        (
            "V4L2_MPEG_VIDEO_HEVC_PROFILE_MAIN_10",
            HEVC_PROFILE_MAIN_10 as u64,
        ),
        (
            "V4L2_STATELESS_HEVC_DECODE_MODE_SLICE_BASED",
            DECODE_MODE_SLICE_BASED as u64,
        ),
        (
            "V4L2_STATELESS_HEVC_DECODE_MODE_FRAME_BASED",
            DECODE_MODE_FRAME_BASED as u64,
        ),
        ("V4L2_STATELESS_HEVC_START_CODE_NONE", START_CODE_NONE as u64),
        (
            "V4L2_STATELESS_HEVC_START_CODE_ANNEX_B",
            START_CODE_ANNEX_B as u64,
        ),
        (
            "V4L2_HEVC_SPS_FLAG_SEPARATE_COLOUR_PLANE",
            HEVC_SPS_SEPARATE_COLOUR_PLANE as u64,
        ),
        (
            "V4L2_HEVC_SPS_FLAG_SCALING_LIST_ENABLED",
            HEVC_SPS_SCALING_LIST_ENABLED as u64,
        ),
        ("V4L2_HEVC_SPS_FLAG_AMP_ENABLED", HEVC_SPS_AMP_ENABLED as u64),
        (
            "V4L2_HEVC_SPS_FLAG_SAMPLE_ADAPTIVE_OFFSET",
            HEVC_SPS_SAMPLE_ADAPTIVE_OFFSET as u64,
        ),
        ("V4L2_HEVC_SPS_FLAG_PCM_ENABLED", HEVC_SPS_PCM_ENABLED as u64),
        (
            "V4L2_HEVC_SPS_FLAG_PCM_LOOP_FILTER_DISABLED",
            HEVC_SPS_PCM_LOOP_FILTER_DISABLED as u64,
        ),
        (
            "V4L2_HEVC_SPS_FLAG_LONG_TERM_REF_PICS_PRESENT",
            HEVC_SPS_LONG_TERM_REF_PICS_PRESENT as u64,
        ),
        (
            "V4L2_HEVC_SPS_FLAG_SPS_TEMPORAL_MVP_ENABLED",
            HEVC_SPS_TEMPORAL_MVP_ENABLED as u64,
        ),
        (
            "V4L2_HEVC_SPS_FLAG_STRONG_INTRA_SMOOTHING_ENABLED",
            HEVC_SPS_STRONG_INTRA_SMOOTHING_ENABLED as u64,
        ),
        (
            "V4L2_HEVC_PPS_FLAG_DEPENDENT_SLICE_SEGMENT_ENABLED",
            HEVC_PPS_DEPENDENT_SLICE_SEGMENT_ENABLED as u64,
        ),
        (
            "V4L2_HEVC_PPS_FLAG_OUTPUT_FLAG_PRESENT",
            HEVC_PPS_OUTPUT_FLAG_PRESENT as u64,
        ),
        (
            "V4L2_HEVC_PPS_FLAG_SIGN_DATA_HIDING_ENABLED",
            HEVC_PPS_SIGN_DATA_HIDING_ENABLED as u64,
        ),
        (
            "V4L2_HEVC_PPS_FLAG_CABAC_INIT_PRESENT",
            HEVC_PPS_CABAC_INIT_PRESENT as u64,
        ),
        (
            "V4L2_HEVC_PPS_FLAG_CONSTRAINED_INTRA_PRED",
            HEVC_PPS_CONSTRAINED_INTRA_PRED as u64,
        ),
        (
            "V4L2_HEVC_PPS_FLAG_TRANSFORM_SKIP_ENABLED",
            HEVC_PPS_TRANSFORM_SKIP_ENABLED as u64,
        ),
        (
            "V4L2_HEVC_PPS_FLAG_CU_QP_DELTA_ENABLED",
            HEVC_PPS_CU_QP_DELTA_ENABLED as u64,
        ),
        (
            "V4L2_HEVC_PPS_FLAG_PPS_SLICE_CHROMA_QP_OFFSETS_PRESENT",
            HEVC_PPS_SLICE_CHROMA_QP_OFFSETS_PRESENT as u64,
        ),
        ("V4L2_HEVC_PPS_FLAG_WEIGHTED_PRED", HEVC_PPS_WEIGHTED_PRED as u64),
        (
            "V4L2_HEVC_PPS_FLAG_WEIGHTED_BIPRED",
            HEVC_PPS_WEIGHTED_BIPRED as u64,
        ),
        (
            "V4L2_HEVC_PPS_FLAG_TRANSQUANT_BYPASS_ENABLED",
            HEVC_PPS_TRANSQUANT_BYPASS_ENABLED as u64,
        ),
        ("V4L2_HEVC_PPS_FLAG_TILES_ENABLED", HEVC_PPS_TILES_ENABLED as u64),
        (
            "V4L2_HEVC_PPS_FLAG_ENTROPY_CODING_SYNC_ENABLED",
            HEVC_PPS_ENTROPY_CODING_SYNC_ENABLED as u64,
        ),
        (
            "V4L2_HEVC_PPS_FLAG_LOOP_FILTER_ACROSS_TILES_ENABLED",
            HEVC_PPS_LOOP_FILTER_ACROSS_TILES_ENABLED as u64,
        ),
        (
            "V4L2_HEVC_PPS_FLAG_PPS_LOOP_FILTER_ACROSS_SLICES_ENABLED",
            HEVC_PPS_LOOP_FILTER_ACROSS_SLICES_ENABLED as u64,
        ),
        (
            "V4L2_HEVC_PPS_FLAG_DEBLOCKING_FILTER_OVERRIDE_ENABLED",
            HEVC_PPS_DEBLOCKING_FILTER_OVERRIDE_ENABLED as u64,
        ),
        (
            "V4L2_HEVC_PPS_FLAG_PPS_DISABLE_DEBLOCKING_FILTER",
            HEVC_PPS_DISABLE_DEBLOCKING_FILTER as u64,
        ),
        (
            "V4L2_HEVC_PPS_FLAG_LISTS_MODIFICATION_PRESENT",
            HEVC_PPS_LISTS_MODIFICATION_PRESENT as u64,
        ),
        (
            "V4L2_HEVC_PPS_FLAG_SLICE_SEGMENT_HEADER_EXTENSION_PRESENT",
            HEVC_PPS_SLICE_SEGMENT_HEADER_EXTENSION_PRESENT as u64,
        ),
        (
            "V4L2_HEVC_PPS_FLAG_DEBLOCKING_FILTER_CONTROL_PRESENT",
            HEVC_PPS_DEBLOCKING_FILTER_CONTROL_PRESENT as u64,
        ),
        (
            "V4L2_HEVC_PPS_FLAG_UNIFORM_SPACING",
            HEVC_PPS_UNIFORM_SPACING as u64,
        ),
        ("V4L2_HEVC_DPB_ENTRIES_NUM_MAX", HEVC_DPB_ENTRIES as u64),
        (
            "V4L2_HEVC_DPB_ENTRY_LONG_TERM_REFERENCE",
            HEVC_DPB_LONG_TERM_REFERENCE as u64,
        ),
        (
            "V4L2_HEVC_SLICE_PARAMS_FLAG_SLICE_SAO_LUMA",
            HEVC_SLICE_SAO_LUMA as u64,
        ),
        (
            "V4L2_HEVC_SLICE_PARAMS_FLAG_SLICE_SAO_CHROMA",
            HEVC_SLICE_SAO_CHROMA as u64,
        ),
        (
            "V4L2_HEVC_SLICE_PARAMS_FLAG_SLICE_TEMPORAL_MVP_ENABLED",
            HEVC_SLICE_TEMPORAL_MVP_ENABLED as u64,
        ),
        (
            "V4L2_HEVC_SLICE_PARAMS_FLAG_MVD_L1_ZERO",
            HEVC_SLICE_MVD_L1_ZERO as u64,
        ),
        (
            "V4L2_HEVC_SLICE_PARAMS_FLAG_CABAC_INIT",
            HEVC_SLICE_CABAC_INIT as u64,
        ),
        (
            "V4L2_HEVC_SLICE_PARAMS_FLAG_COLLOCATED_FROM_L0",
            HEVC_SLICE_COLLOCATED_FROM_L0 as u64,
        ),
        (
            "V4L2_HEVC_SLICE_PARAMS_FLAG_SLICE_DEBLOCKING_FILTER_DISABLED",
            HEVC_SLICE_DEBLOCKING_FILTER_DISABLED as u64,
        ),
        (
            "V4L2_HEVC_SLICE_PARAMS_FLAG_SLICE_LOOP_FILTER_ACROSS_SLICES_ENABLED",
            HEVC_SLICE_LOOP_FILTER_ACROSS_SLICES_ENABLED as u64,
        ),
        (
            "V4L2_HEVC_SLICE_PARAMS_FLAG_DEPENDENT_SLICE_SEGMENT",
            HEVC_SLICE_DEPENDENT_SLICE_SEGMENT as u64,
        ),
        (
            "V4L2_HEVC_DECODE_PARAM_FLAG_IRAP_PIC",
            HEVC_DECODE_IRAP_PIC as u64,
        ),
        ("V4L2_HEVC_DECODE_PARAM_FLAG_IDR_PIC", HEVC_DECODE_IDR_PIC as u64),
        (
            "V4L2_HEVC_DECODE_PARAM_FLAG_NO_OUTPUT_OF_PRIOR",
            HEVC_DECODE_NO_OUTPUT_OF_PRIOR as u64,
        ),
        ("V4L2_CID_STATELESS_H264_DECODE_MODE", H264_DECODE_MODE as u64),
        ("V4L2_CID_STATELESS_H264_START_CODE", H264_START_CODE as u64),
        ("V4L2_CID_STATELESS_H264_SPS", H264_SPS as u64),
        ("V4L2_CID_STATELESS_H264_PPS", H264_PPS as u64),
        (
            "V4L2_CID_STATELESS_H264_SCALING_MATRIX",
            H264_SCALING_MATRIX as u64,
        ),
        ("V4L2_CID_STATELESS_H264_PRED_WEIGHTS", H264_PRED_WEIGHTS as u64),
        ("V4L2_CID_STATELESS_H264_SLICE_PARAMS", H264_SLICE_PARAMS as u64),
        ("V4L2_CID_STATELESS_H264_DECODE_PARAMS", H264_DECODE_PARAMS as u64),
        ("V4L2_CID_MPEG_VIDEO_H264_PROFILE", H264_PROFILE as u64),
        (
            "V4L2_MPEG_VIDEO_H264_PROFILE_CONSTRAINED_BASELINE",
            H264_PROFILE_CONSTRAINED_BASELINE as u64,
        ),
        ("V4L2_MPEG_VIDEO_H264_PROFILE_MAIN", H264_PROFILE_MAIN as u64),
        ("V4L2_MPEG_VIDEO_H264_PROFILE_HIGH", H264_PROFILE_HIGH as u64),
        (
            "V4L2_MPEG_VIDEO_H264_PROFILE_HIGH_10",
            H264_PROFILE_HIGH_10 as u64,
        ),
        (
            "V4L2_STATELESS_H264_DECODE_MODE_SLICE_BASED",
            DECODE_MODE_SLICE_BASED as u64,
        ),
        (
            "V4L2_STATELESS_H264_DECODE_MODE_FRAME_BASED",
            DECODE_MODE_FRAME_BASED as u64,
        ),
        ("V4L2_STATELESS_H264_START_CODE_NONE", START_CODE_NONE as u64),
        (
            "V4L2_STATELESS_H264_START_CODE_ANNEX_B",
            START_CODE_ANNEX_B as u64,
        ),
        (
            "V4L2_H264_SPS_FLAG_DELTA_PIC_ORDER_ALWAYS_ZERO",
            H264_SPS_DELTA_PIC_ORDER_ALWAYS_ZERO as u64,
        ),
        (
            "V4L2_H264_SPS_FLAG_FRAME_MBS_ONLY",
            H264_SPS_FRAME_MBS_ONLY as u64,
        ),
        (
            "V4L2_H264_SPS_FLAG_MB_ADAPTIVE_FRAME_FIELD",
            H264_SPS_MB_ADAPTIVE_FRAME_FIELD as u64,
        ),
        (
            "V4L2_H264_SPS_FLAG_DIRECT_8X8_INFERENCE",
            H264_SPS_DIRECT_8X8_INFERENCE as u64,
        ),
        (
            "V4L2_H264_SPS_CONSTRAINT_SET1_FLAG",
            H264_SPS_CONSTRAINT_SET1 as u64,
        ),
        (
            "V4L2_H264_PPS_FLAG_ENTROPY_CODING_MODE",
            H264_PPS_ENTROPY_CODING_MODE as u64,
        ),
        ("V4L2_H264_PPS_FLAG_WEIGHTED_PRED", H264_PPS_WEIGHTED_PRED as u64),
        (
            "V4L2_H264_PPS_FLAG_DEBLOCKING_FILTER_CONTROL_PRESENT",
            H264_PPS_DEBLOCKING_FILTER_CONTROL_PRESENT as u64,
        ),
        (
            "V4L2_H264_PPS_FLAG_CONSTRAINED_INTRA_PRED",
            H264_PPS_CONSTRAINED_INTRA_PRED as u64,
        ),
        (
            "V4L2_H264_PPS_FLAG_REDUNDANT_PIC_CNT_PRESENT",
            H264_PPS_REDUNDANT_PIC_CNT_PRESENT as u64,
        ),
        (
            "V4L2_H264_PPS_FLAG_TRANSFORM_8X8_MODE",
            H264_PPS_TRANSFORM_8X8_MODE as u64,
        ),
        (
            "V4L2_H264_PPS_FLAG_SCALING_MATRIX_PRESENT",
            H264_PPS_SCALING_MATRIX_PRESENT as u64,
        ),
        (
            "V4L2_H264_SLICE_FLAG_DIRECT_SPATIAL_MV_PRED",
            H264_SLICE_DIRECT_SPATIAL_MV_PRED as u64,
        ),
        (
            "V4L2_H264_SLICE_FLAG_SP_FOR_SWITCH",
            H264_SLICE_SP_FOR_SWITCH as u64,
        ),
        ("V4L2_H264_FRAME_REF", H264_FRAME_REF as u64),
        ("V4L2_H264_DPB_ENTRY_FLAG_VALID", H264_DPB_VALID as u64),
        ("V4L2_H264_DPB_ENTRY_FLAG_ACTIVE", H264_DPB_ACTIVE as u64),
        ("V4L2_H264_DPB_ENTRY_FLAG_LONG_TERM", H264_DPB_LONG_TERM as u64),
        ("V4L2_H264_DECODE_PARAM_FLAG_IDR_PIC", H264_DECODE_IDR_PIC as u64),
        (
            "V4L2_H264_DECODE_PARAM_FLAG_FIELD_PIC",
            H264_DECODE_FIELD_PIC as u64,
        ),
        (
            "V4L2_H264_DECODE_PARAM_FLAG_BOTTOM_FIELD",
            H264_DECODE_BOTTOM_FIELD as u64,
        ),
        ("V4L2_H264_DECODE_PARAM_FLAG_PFRAME", H264_DECODE_PFRAME as u64),
        ("V4L2_H264_DECODE_PARAM_FLAG_BFRAME", H264_DECODE_BFRAME as u64),
        (
            "V4L2_H264_SPS_FLAG_GAPS_IN_FRAME_NUM_VALUE_ALLOWED",
            H264_SPS_GAPS_IN_FRAME_NUM_ALLOWED as u64,
        ),
        (
            "V4L2_H264_PPS_FLAG_BOTTOM_FIELD_PIC_ORDER_IN_FRAME_PRESENT",
            H264_PPS_BOTTOM_FIELD_PIC_ORDER_IN_FRAME as u64,
        ),
        ("VIDIOC_QUERYCAP", QUERYCAP as u64),
        ("VIDIOC_ENUM_FMT", ENUM_FMT as u64),
        ("VIDIOC_G_FMT", G_FMT as u64),
        ("VIDIOC_S_FMT", S_FMT as u64),
        ("VIDIOC_REQBUFS", REQBUFS as u64),
        ("VIDIOC_QUERYBUF", QUERYBUF as u64),
        ("VIDIOC_QBUF", QBUF as u64),
        ("VIDIOC_EXPBUF", EXPBUF as u64),
        ("VIDIOC_DQBUF", DQBUF as u64),
        ("VIDIOC_STREAMON", STREAMON as u64),
        ("VIDIOC_STREAMOFF", STREAMOFF as u64),
        ("VIDIOC_QUERYMENU", QUERYMENU as u64),
        ("VIDIOC_S_EXT_CTRLS", S_EXT_CTRLS as u64),
        ("VIDIOC_QUERY_EXT_CTRL", QUERY_EXT_CTRL as u64),
        ("V4L2_CAP_VIDEO_M2M_MPLANE", CAP_VIDEO_M2M_MPLANE as u64),
        ("V4L2_CAP_VIDEO_M2M", CAP_VIDEO_M2M as u64),
        ("V4L2_CAP_STREAMING", CAP_STREAMING as u64),
        ("V4L2_CAP_DEVICE_CAPS", CAP_DEVICE_CAPS as u64),
        ("V4L2_BUF_TYPE_VIDEO_CAPTURE", BUF_TYPE_CAPTURE as u64),
        ("V4L2_BUF_TYPE_VIDEO_OUTPUT", BUF_TYPE_OUTPUT as u64),
        (
            "V4L2_BUF_TYPE_VIDEO_CAPTURE_MPLANE",
            BUF_TYPE_CAPTURE_MPLANE as u64,
        ),
        ("V4L2_BUF_TYPE_VIDEO_OUTPUT_MPLANE", BUF_TYPE_OUTPUT_MPLANE as u64),
        ("V4L2_BUF_FLAG_ERROR", BUF_FLAG_ERROR as u64),
        ("V4L2_BUF_FLAG_M2M_HOLD_CAPTURE_BUF", BUF_FLAG_HOLD_CAPTURE as u64),
        ("V4L2_BUF_FLAG_REQUEST_FD", BUF_FLAG_REQUEST_FD as u64),
        ("V4L2_MEMORY_MMAP", MEMORY_MMAP as u64),
        ("V4L2_MEMORY_DMABUF", MEMORY_DMABUF as u64),
        ("V4L2_FIELD_NONE", FIELD_NONE as u64),
        ("V4L2_CTRL_FLAG_DYNAMIC_ARRAY", CTRL_FLAG_DYNAMIC_ARRAY as u64),
        ("V4L2_CTRL_FLAG_DISABLED", CTRL_FLAG_DISABLED as u64),
        ("V4L2_CTRL_TYPE_MENU", CTRL_TYPE_MENU as u64),
        ("V4L2_CTRL_WHICH_CUR_VAL", CTRL_WHICH_CURRENT as u64),
        ("V4L2_CTRL_WHICH_REQUEST_VAL", CTRL_WHICH_REQUEST as u64),
        ("V4L2_PIX_FMT_HEVC_SLICE", PIX_HEVC_SLICE as u64),
        ("V4L2_PIX_FMT_H264_SLICE", PIX_H264_SLICE as u64),
        ("V4L2_PIX_FMT_NV12", PIX_NV12 as u64),
        ("V4L2_PIX_FMT_P010", PIX_P010 as u64),
        (
            "V4L2_CTRL_FLAG_NEXT_CTRL | V4L2_CTRL_FLAG_NEXT_COMPOUND",
            CTRL_FLAG_NEXT as u64,
        ),
        ("MEDIA_IOC_REQUEST_ALLOC", MEDIA_REQUEST_ALLOC as u64),
        ("MEDIA_REQUEST_IOC_QUEUE", MEDIA_REQUEST_QUEUE as u64),
        ("MEDIA_REQUEST_IOC_REINIT", MEDIA_REQUEST_REINIT as u64),
        ("DMA_BUF_IOCTL_SYNC", DMA_BUF_SYNC as u64),
        ("DMA_BUF_SYNC_READ", DMA_BUF_SYNC_READ as u64),
        ("DMA_BUF_SYNC_WRITE", DMA_BUF_SYNC_WRITE as u64),
        ("DMA_BUF_SYNC_END", DMA_BUF_SYNC_END as u64),
    ] {
        writeln!(
            c,
            "_Static_assert((unsigned long long)({name}) == {ours}ull, \"{name}\");"
        )
        .unwrap();
    }
    layout::check("kernel_layout.c", &c, &[]);
}
