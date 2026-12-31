//! HEVC (H.265), Main and Main 10. Section numbers are those of ITU-T H.265.
#![forbid(unsafe_code)]

use super::{
    fits, Abilities, Control, Fault, Film, Format, Opening, References, Refusal, Request, Sent, Slice,
};
use crate::bits::Bits;
use crate::border::kernel_abi::*;
use crate::border::plain::{all_bytes, bytes, read, Writable};
use crate::border::va_abi::*;
use crate::say::say;

pub const PROFILES: &[(i32, &[u8])] = &[(PROFILE_HEVC_MAIN, &[8]), (PROFILE_HEVC_MAIN10, &[8, 10])];

const SLICE_B: u32 = 0;
const SLICE_P: u32 = 1;
const SLICE_I: u32 = 2;
const START_CODE: [u8; 3] = [0, 0, 1];
/// The most slices in a picture of any film (table A.8, level 6.2).
const MOST_SLICES: usize = 600;

#[derive(Default)]
pub struct Hevc {
    film: Option<Film>,
    /// A request holds a whole picture; otherwise one slice.
    takes_pictures: bool,
    /// The most slices in one request.
    slices_at_once: usize,
    takes_slices: bool,
    entry_points: usize,
    takes_matrix: bool,
    has_start_codes: bool,
    /// The bytes that one of the decoder's buffers holds.
    room: usize,
    /// A picture was missing, and another one stood in for it. Said once a film.
    had_stand_in: bool,
}

impl Format for Hevc {
    fn start(&mut self, decoder: &Abilities, film: &Film) -> Result<Opening, Refusal> {
        if !PROFILES
            .iter()
            .any(|(profile, depths)| *profile == film.profile && depths.contains(&film.depth))
        {
            return Err(Refusal::Profile);
        }
        let profile = if film.profile == PROFILE_HEVC_MAIN10 {
            HEVC_PROFILE_MAIN_10
        } else {
            HEVC_PROFILE_MAIN
        };
        // A decoder without the menu is tried: Main and Main 10 differ in depth and size only, and
        // the sequence below shows both.
        if decoder.takes(HEVC_PROFILE, profile) == Some(false) {
            return Err(Refusal::Profile);
        }
        if [HEVC_SPS, HEVC_PPS, HEVC_DECODE_PARAMS]
            .iter()
            .any(|it| !decoder.has(*it))
        {
            return Err(Refusal::Decoder("HEVC's parameter sets"));
        }
        self.room = decoder.room;
        self.takes_slices = decoder.has(HEVC_SLICE_PARAMS);
        self.takes_matrix = decoder.has(HEVC_SCALING_MATRIX);
        self.entry_points = decoder.entries(HEVC_ENTRY_POINT_OFFSETS);
        self.slices_at_once = if self.takes_slices {
            decoder.entries(HEVC_SLICE_PARAMS)
        } else {
            usize::MAX
        };
        let by_picture = decoder.offers(HEVC_DECODE_MODE, DECODE_MODE_FRAME_BASED);
        let by_slice = decoder.offers(HEVC_DECODE_MODE, DECODE_MODE_SLICE_BASED) && self.takes_slices;
        // Whole pictures only where any film's picture fits, or where the decoder takes no list of
        // slices at all. A film may start with one slice a picture and have many later, when it is
        // too late to change over. A decoder that takes whole pictures only gets those that fit.
        let has_room = self.slices_at_once >= MOST_SLICES || cfg!(feature = "by-picture");
        self.takes_pictures = by_picture && (has_room && !cfg!(feature = "by-slice") || !by_slice);
        let mode = match (self.takes_pictures, by_slice) {
            (true, _) => DECODE_MODE_FRAME_BASED,
            (false, true) => DECODE_MODE_SLICE_BASED,
            (false, false) => return Err(Refusal::Decoder("a way to hand over HEVC's slices")),
        };
        // Without a list of slices, only start codes tell where one begins.
        let forms = if self.takes_slices {
            [START_CODE_NONE, START_CODE_ANNEX_B]
        } else {
            [START_CODE_ANNEX_B, START_CODE_NONE]
        };
        let start_code = forms
            .into_iter()
            .find(|it| decoder.offers(HEVC_START_CODE, *it))
            .ok_or(Refusal::Decoder("a form of HEVC's slices"))?;
        self.has_start_codes = start_code == START_CODE_ANNEX_B;
        // A film that begins with one slice a picture would open, and fail in the middle.
        if !self.takes_slices && !self.has_start_codes {
            return Err(Refusal::Decoder("a way to tell where HEVC's slices begin"));
        }
        self.film = Some(*film);
        Ok(Opening {
            ways: vec![
                control(HEVC_DECODE_MODE, &(mode as i32)),
                control(HEVC_START_CODE, &(start_code as i32)),
            ],
            sequence: control(HEVC_SPS, &plain_sequence(film)),
        })
    }

    fn size(&self, sent: &Sent) -> Option<(u32, u32)> {
        let picture: PictureParametersHevc = read(&sent.picture)?;
        Some((
            picture.pic_width_in_luma_samples as u32,
            picture.pic_height_in_luma_samples as u32,
        ))
    }

    fn picture(&mut self, sent: &Sent, references: &References) -> Result<Vec<Request>, Fault> {
        let film = self.film.ok_or(Fault::Broken("a picture before the start"))?;
        let picture: PictureParametersHevc =
            read(&sent.picture).ok_or(Fault::Broken("the picture's parameters"))?;
        let sps = sequence(&picture, &film)?;
        let mut dpb = Dpb::new(&picture, references)?;
        if dpb.has_stand_in && !self.had_stand_in {
            self.had_stand_in = true;
            say(format_args!(
                "a picture that was never decoded is referred to: the nearest stands in"
            ));
        }
        let matrix = self.matrix(&picture, sent)?;

        if sent.slices.len() > MOST_SLICES {
            return Err(Fault::Broken("more slices than a picture may have"));
        }
        let slices = sent
            .slices
            .iter()
            .map(|it| SentSlice::new(it, &picture, &dpb))
            .collect::<Result<Vec<_>, _>>()?;
        let first = slices.first().ok_or(Fault::Broken("a picture without slices"))?;
        // 7.4.7.1: the same for all slices of a picture.
        if slices
            .iter()
            .any(|it| it.header.picture_set != first.header.picture_set)
        {
            return Err(Fault::Broken("slices of several picture parameter sets"));
        }
        // The reference set is the same for all of them too, and the lists start from it.
        let with_lists = slices
            .iter()
            .find(|it| it.header.kind < SLICE_I && !it.header.is_dependent);
        dpb.order_long_term(&first.header.long_term, with_lists.map(|it| &it.sent));
        let pps = picture_set(&picture, first.header.picture_set)?;
        let decode = decode_params(&picture, &dpb, first);

        if self.takes_pictures && slices.len() > self.slices_at_once {
            return Err(Fault::NotOffered("as many slices in one picture"));
        }
        let prefix: &[u8] = if self.has_start_codes { &START_CODE } else { &[] };
        fits(slices.iter().map(|it| prefix.len() + it.nal.len()), self.room)?;
        let mut translated: Vec<(&SentSlice, HevcSliceParams)> = Vec::with_capacity(slices.len());
        let mut independent = None;
        for slice in &slices {
            let parameters = if slice.header.is_dependent {
                let before: &HevcSliceParams = independent
                    .as_ref()
                    .ok_or(Fault::Broken("a dependent slice without the one before"))?;
                slice.dependent_parameters(before, prefix.len())?
            } else {
                *independent.insert(slice.parameters(&picture, &dpb, prefix.len())?)
            };
            translated.push((slice, parameters));
        }
        let groups = translated.chunks(if self.takes_pictures { slices.len() } else { 1 });
        let last = groups.len() - 1;
        groups
            .enumerate()
            .map(|(at, group)| {
                let mut controls = vec![
                    control(HEVC_SPS, &sps),
                    control(HEVC_PPS, &pps),
                    control(HEVC_DECODE_PARAMS, &decode),
                ];
                controls.extend(matrix.iter().map(|it| control(HEVC_SCALING_MATRIX, it)));
                let mut data = Vec::new();
                let mut parameters = Vec::new();
                let mut entry_points = Vec::new();
                for (slice, its) in group {
                    parameters.push(*its);
                    entry_points.extend_from_slice(&slice.header.entry_points);
                    data.extend_from_slice(prefix);
                    data.extend_from_slice(slice.nal);
                }
                if self.takes_slices {
                    controls.push(Control {
                        id: HEVC_SLICE_PARAMS,
                        value: all_bytes(&parameters),
                    });
                }
                if self.entry_points > 0 && !entry_points.is_empty() {
                    if entry_points.len() > self.entry_points {
                        return Err(Fault::NotOffered("as many entry points in one picture"));
                    }
                    controls.push(Control {
                        id: HEVC_ENTRY_POINT_OFFSETS,
                        value: all_bytes(&entry_points),
                    });
                }
                Ok(Request {
                    controls,
                    data,
                    is_continued: at < last,
                })
            })
            .collect()
    }
}

impl Hevc {
    fn matrix(
        &self,
        picture: &PictureParametersHevc,
        sent: &Sent,
    ) -> Result<Option<HevcScalingMatrix>, Fault> {
        if !bit(picture.pic_fields, 4) {
            return Ok(None);
        }
        if !self.takes_matrix {
            return Err(Fault::NotOffered("scaling lists"));
        }
        let lists: MatrixHevc = sent
            .matrix
            .as_deref()
            .and_then(read)
            // Also the format's own lists come from the player (va_dec_hevc.h, "app still needs to
            // send in this structure with default matrix values").
            .ok_or(Fault::Broken("scaling lists that are used and were not sent"))?;
        // Both keep them in rows (va_dec_hevc.h, "raster scan order"), not in the film's order.
        Ok(Some(HevcScalingMatrix {
            list_4x4: lists.list_4x4,
            list_8x8: lists.list_8x8,
            list_16x16: lists.list_16x16,
            list_32x32: lists.list_32x32,
            dc_16x16: lists.dc_16x16,
            dc_32x32: lists.dc_32x32,
        }))
    }
}

fn control<T: Writable>(id: u32, value: &T) -> Control {
    Control {
        id,
        value: bytes(value).to_vec(),
    }
}

/// Collects the kernel's flags from libva's bits.
fn flags(pairs: &[(bool, u64)]) -> u64 {
    pairs
        .iter()
        .filter(|(is_set, _)| *is_set)
        .fold(0, |all, (_, flag)| all | flag)
}

/// The picture's size in coding tree blocks, and the size of one (7.4.3.2.1).
struct Blocks {
    width: u32,
    height: u32,
    /// CtbLog2SizeY.
    shift: u32,
}

fn blocks(picture: &PictureParametersHevc) -> Result<Blocks, Fault> {
    let shift = picture.log2_min_luma_coding_block_size_minus3 as u32
        + 3
        + picture.log2_diff_max_min_luma_coding_block_size as u32;
    if !(4..=6).contains(&shift) {
        return Err(Fault::Broken("the size of the coding blocks"));
    }
    let count = |samples: u16| (samples as u32).div_ceil(1 << shift);
    Ok(Blocks {
        width: count(picture.pic_width_in_luma_samples),
        height: count(picture.pic_height_in_luma_samples),
        shift,
    })
}

/// A sequence of the film's size and depth, in blocks of 64 down to 8, with no tool switched on.
fn plain_sequence(film: &Film) -> HevcSps {
    // Whole blocks of 8 (7.4.3.2.1); the film's limits keep this within 16 bits.
    let side = |samples: u32| samples.next_multiple_of(8) as u16;
    HevcSps {
        pic_width_in_luma_samples: side(film.width),
        pic_height_in_luma_samples: side(film.height),
        bit_depth_luma_minus8: film.depth - 8,
        bit_depth_chroma_minus8: film.depth - 8,
        sps_max_dec_pic_buffering_minus1: 4,
        log2_diff_max_min_luma_coding_block_size: 3,
        log2_diff_max_min_luma_transform_block_size: 3,
        chroma_format_idc: 1,
        ..Default::default()
    }
}

fn sequence(picture: &PictureParametersHevc, film: &Film) -> Result<HevcSps, Fault> {
    let (width, height) = (
        picture.pic_width_in_luma_samples,
        picture.pic_height_in_luma_samples,
    );
    if width == 0 || height == 0 || width as u32 > film.width || height as u32 > film.height {
        return Err(Fault::Broken("a picture larger than the film"));
    }
    if picture.pic_fields & 3 != 1 || bit(picture.pic_fields, 2) {
        return Err(Fault::NotOffered("colour that is not 4:2:0"));
    }
    if [picture.bit_depth_luma_minus8, picture.bit_depth_chroma_minus8]
        .iter()
        .any(|it| *it != film.depth - 8)
    {
        return Err(Fault::NotOffered("a depth other than the film's"));
    }
    let fields = |at| bit(picture.pic_fields, at);
    let slices = |at| bit(picture.slice_parsing_fields, at);
    let has_plain_blocks = fields(3);
    check_sequence(picture, has_plain_blocks)?;
    // Unused, they say nothing: what a player leaves there is not handed on.
    let plain = |it| if has_plain_blocks { it } else { 0 };
    Ok(HevcSps {
        pic_width_in_luma_samples: width,
        pic_height_in_luma_samples: height,
        bit_depth_luma_minus8: picture.bit_depth_luma_minus8,
        bit_depth_chroma_minus8: picture.bit_depth_chroma_minus8,
        log2_max_pic_order_cnt_lsb_minus4: picture.log2_max_pic_order_cnt_lsb_minus4,
        sps_max_dec_pic_buffering_minus1: picture.sps_max_dec_pic_buffering_minus1,
        // libva only says whether pictures change their order at all (NoPicReorderingFlag).
        sps_max_num_reorder_pics: if fields(19) {
            0
        } else {
            picture.sps_max_dec_pic_buffering_minus1
        },
        log2_min_luma_coding_block_size_minus3: picture.log2_min_luma_coding_block_size_minus3,
        log2_diff_max_min_luma_coding_block_size: picture.log2_diff_max_min_luma_coding_block_size,
        log2_min_luma_transform_block_size_minus2: picture.log2_min_transform_block_size_minus2,
        log2_diff_max_min_luma_transform_block_size: picture.log2_diff_max_min_transform_block_size,
        max_transform_hierarchy_depth_inter: picture.max_transform_hierarchy_depth_inter,
        max_transform_hierarchy_depth_intra: picture.max_transform_hierarchy_depth_intra,
        pcm_sample_bit_depth_luma_minus1: plain(picture.pcm_sample_bit_depth_luma_minus1),
        pcm_sample_bit_depth_chroma_minus1: plain(picture.pcm_sample_bit_depth_chroma_minus1),
        log2_min_pcm_luma_coding_block_size_minus3: plain(picture.log2_min_pcm_luma_coding_block_size_minus3),
        log2_diff_max_min_pcm_luma_coding_block_size: plain(
            picture.log2_diff_max_min_pcm_luma_coding_block_size,
        ),
        num_short_term_ref_pic_sets: picture.num_short_term_ref_pic_sets,
        num_long_term_ref_pics_sps: picture.num_long_term_ref_pic_sps,
        chroma_format_idc: 1,
        flags: flags(&[
            (has_plain_blocks, HEVC_SPS_PCM_ENABLED),
            (fields(4), HEVC_SPS_SCALING_LIST_ENABLED),
            (fields(6), HEVC_SPS_AMP_ENABLED),
            (fields(7), HEVC_SPS_STRONG_INTRA_SMOOTHING_ENABLED),
            (fields(18), HEVC_SPS_PCM_LOOP_FILTER_DISABLED),
            (slices(1), HEVC_SPS_LONG_TERM_REF_PICS_PRESENT),
            (slices(2), HEVC_SPS_TEMPORAL_MVP_ENABLED),
            (slices(7), HEVC_SPS_SAMPLE_ADAPTIVE_OFFSET),
        ]),
        ..Default::default()
    })
}

/// `Broken` unless all of it is so.
fn hold(is_so: &[bool], what: &'static str) -> Result<(), Fault> {
    is_so
        .iter()
        .all(|it| *it)
        .then_some(())
        .ok_or(Fault::Broken(what))
}

/// What the format allows for a sequence (7.4.3.2.1). The decoder's driver may trust these.
fn check_sequence(picture: &PictureParametersHevc, has_plain_blocks: bool) -> Result<(), Fault> {
    let most = blocks(picture)?.shift;
    let least = picture.log2_min_luma_coding_block_size_minus3 as u32 + 3;
    let least_transform = picture.log2_min_transform_block_size_minus2 as u32 + 2;
    let most_transform = least_transform + picture.log2_diff_max_min_transform_block_size as u32;
    let is_whole = |side: u16| (side as u32).is_multiple_of(1 << least);
    hold(
        &[
            is_whole(picture.pic_width_in_luma_samples),
            is_whole(picture.pic_height_in_luma_samples),
        ],
        "a size that is not in whole blocks",
    )?;
    hold(
        &[
            least_transform < least,
            most_transform <= most.min(5),
            least_transform + picture.max_transform_hierarchy_depth_inter as u32 <= most,
            least_transform + picture.max_transform_hierarchy_depth_intra as u32 <= most,
        ],
        "the sizes of the transform blocks",
    )?;
    let least_plain = picture.log2_min_pcm_luma_coding_block_size_minus3 as u32 + 3;
    let most_plain = least_plain + picture.log2_diff_max_min_pcm_luma_coding_block_size as u32;
    let is_plain_so = least_plain >= least.min(5)
        && most_plain <= most.min(5)
        && picture.pcm_sample_bit_depth_luma_minus1 < picture.bit_depth_luma_minus8 + 8
        && picture.pcm_sample_bit_depth_chroma_minus1 < picture.bit_depth_chroma_minus8 + 8;
    hold(&[!has_plain_blocks || is_plain_so], "blocks kept as they are")?;
    hold(
        &[
            picture.log2_max_pic_order_cnt_lsb_minus4 <= 12,
            picture.sps_max_dec_pic_buffering_minus1 <= 15,
            picture.num_short_term_ref_pic_sets <= 64,
            picture.num_long_term_ref_pic_sps <= 32,
        ],
        "the sequence's references",
    )
}

/// The least quantizer: deeper films go further down (7.4.3.2.1, QpBdOffset).
fn least_quantizer(picture: &PictureParametersHevc) -> i32 {
    -6 * picture.bit_depth_luma_minus8 as i32
}

/// The same for the picture's own set (7.4.3.3.1).
fn check_picture_set(picture: &PictureParametersHevc) -> Result<(), Fault> {
    let first = 26 + picture.init_qp_minus26 as i32;
    hold(
        &[
            (least_quantizer(picture)..=51).contains(&first),
            picture.diff_cu_qp_delta_depth <= picture.log2_diff_max_min_luma_coding_block_size,
            (-12..=12).contains(&picture.pps_cb_qp_offset),
            (-12..=12).contains(&picture.pps_cr_qp_offset),
        ],
        "the picture's quantizers",
    )?;
    hold(
        &[
            (-6..=6).contains(&picture.pps_beta_offset_div2),
            (-6..=6).contains(&picture.pps_tc_offset_div2),
            picture.log2_parallel_merge_level_minus2 as u32 + 2 <= blocks(picture)?.shift,
            picture.num_ref_idx_l0_default_active_minus1 <= 14,
            picture.num_ref_idx_l1_default_active_minus1 <= 14,
            picture.num_extra_slice_header_bits <= 7,
        ],
        "the picture's parameters",
    )
}

fn picture_set(picture: &PictureParametersHevc, id: u8) -> Result<HevcPps, Fault> {
    check_picture_set(picture)?;
    let fields = |at| bit(picture.pic_fields, at);
    let slices = |at| bit(picture.slice_parsing_fields, at);
    let has_tiles = fields(14);
    let mut pps = HevcPps {
        pic_parameter_set_id: id,
        num_extra_slice_header_bits: picture.num_extra_slice_header_bits,
        num_ref_idx_l0_default_active_minus1: picture.num_ref_idx_l0_default_active_minus1,
        num_ref_idx_l1_default_active_minus1: picture.num_ref_idx_l1_default_active_minus1,
        init_qp_minus26: picture.init_qp_minus26,
        diff_cu_qp_delta_depth: picture.diff_cu_qp_delta_depth,
        pps_cb_qp_offset: picture.pps_cb_qp_offset,
        pps_cr_qp_offset: picture.pps_cr_qp_offset,
        pps_beta_offset_div2: picture.pps_beta_offset_div2,
        pps_tc_offset_div2: picture.pps_tc_offset_div2,
        log2_parallel_merge_level_minus2: picture.log2_parallel_merge_level_minus2,
        flags: flags(&[
            (fields(5), HEVC_PPS_TRANSFORM_SKIP_ENABLED),
            (fields(8), HEVC_PPS_SIGN_DATA_HIDING_ENABLED),
            (fields(9), HEVC_PPS_CONSTRAINED_INTRA_PRED),
            (fields(10), HEVC_PPS_CU_QP_DELTA_ENABLED),
            (fields(11), HEVC_PPS_WEIGHTED_PRED),
            (fields(12), HEVC_PPS_WEIGHTED_BIPRED),
            (fields(13), HEVC_PPS_TRANSQUANT_BYPASS_ENABLED),
            (has_tiles, HEVC_PPS_TILES_ENABLED),
            (fields(15), HEVC_PPS_ENTROPY_CODING_SYNC_ENABLED),
            (fields(16), HEVC_PPS_LOOP_FILTER_ACROSS_SLICES_ENABLED),
            (fields(17), HEVC_PPS_LOOP_FILTER_ACROSS_TILES_ENABLED),
            (slices(0), HEVC_PPS_LISTS_MODIFICATION_PRESENT),
            (slices(3), HEVC_PPS_CABAC_INIT_PRESENT),
            (slices(4), HEVC_PPS_OUTPUT_FLAG_PRESENT),
            (slices(5), HEVC_PPS_DEPENDENT_SLICE_SEGMENT_ENABLED),
            (slices(6), HEVC_PPS_SLICE_CHROMA_QP_OFFSETS_PRESENT),
            (slices(8), HEVC_PPS_DEBLOCKING_FILTER_OVERRIDE_ENABLED),
            (slices(9), HEVC_PPS_DISABLE_DEBLOCKING_FILTER),
            (slices(10), HEVC_PPS_SLICE_SEGMENT_HEADER_EXTENSION_PRESENT),
            // libva does not carry this one; the film must have set it to say any of these.
            (
                slices(8)
                    || slices(9)
                    || picture.pps_beta_offset_div2 != 0
                    || picture.pps_tc_offset_div2 != 0,
                HEVC_PPS_DEBLOCKING_FILTER_CONTROL_PRESENT,
            ),
            // What the film means where it has no tiles and so does not say (7.4.3.3.1). With tiles,
            // libva gives each one's size, which holds for both ways.
            (!has_tiles, HEVC_PPS_UNIFORM_SPACING),
        ]),
        ..Default::default()
    };
    if has_tiles {
        let Blocks { width, height, .. } = blocks(picture)?;
        pps.num_tile_columns_minus1 = picture.num_tile_columns_minus1;
        pps.num_tile_rows_minus1 = picture.num_tile_rows_minus1;
        tiles(
            &mut pps.column_width_minus1,
            picture.num_tile_columns_minus1,
            &picture.column_width_minus1,
            width,
        )?;
        tiles(
            &mut pps.row_height_minus1,
            picture.num_tile_rows_minus1,
            &picture.row_height_minus1,
            height,
        )?;
    }
    Ok(pps)
}

/// The tiles' sizes along one side. libva has no room for the last of the most tiles that the
/// format allows, so the last one is always what the others leave.
fn tiles(out: &mut [u8], last: u8, sizes_minus1: &[u16], total: u32) -> Result<(), Fault> {
    let last = last as usize;
    if last >= out.len() || last > sizes_minus1.len() {
        return Err(Fault::Broken("the number of tiles"));
    }
    let mut left = total;
    for (to, from) in out.iter_mut().zip(&sizes_minus1[..last]) {
        left = left
            .checked_sub(*from as u32 + 1)
            .ok_or(Fault::Broken("the sizes of the tiles"))?;
        *to = u8::try_from(*from).map_err(|_| Fault::NotOffered("tiles this large"))?;
    }
    let size = left
        .checked_sub(1)
        .ok_or(Fault::Broken("the sizes of the tiles"))?;
    out[last] = u8::try_from(size).map_err(|_| Fault::NotOffered("tiles this large"))?;
    Ok(())
}

/// Which field of a frame a picture is, if it is one (V4L2_HEVC_SEI_PIC_STRUCT_*). HEVC decodes it
/// like any other picture; it only says how to show it.
fn field(flags: u32) -> u8 {
    match (
        flags & PICTURE_HEVC_FIELD_PIC != 0,
        flags & PICTURE_HEVC_BOTTOM_FIELD != 0,
    ) {
        (false, _) => 0,
        (true, false) => 1,
        (true, true) => 2,
    }
}

/// How libva marks a picture that this one refers to: an earlier, a later or a long-term one.
const IN_USE: u32 =
    PICTURE_HEVC_RPS_ST_CURR_BEFORE | PICTURE_HEVC_RPS_ST_CURR_AFTER | PICTURE_HEVC_RPS_LT_CURR;

/// The pictures that this one, or a later one, refers to.
struct Dpb {
    entries: Vec<HevcDpbEntry>,
    /// For each of libva's places, the one in `entries`.
    places: [Option<u8>; 15],
    before: Vec<u8>,
    after: Vec<u8>,
    long_term: Vec<u8>,
    has_stand_in: bool,
}

impl Dpb {
    fn new(picture: &PictureParametersHevc, references: &References) -> Result<Dpb, Fault> {
        let mut dpb = Dpb {
            entries: Vec::new(),
            places: [None; 15],
            before: vec![],
            after: vec![],
            long_term: vec![],
            has_stand_in: false,
        };
        let mut listed: Vec<(usize, &PictureHevc)> = picture
            .references
            .iter()
            .enumerate()
            .filter(|(_, it)| it.surface != INVALID_SURFACE && it.flags & PICTURE_HEVC_INVALID == 0)
            .collect();
        // Those that this picture uses first, then those kept for later ones.
        listed.sort_by_key(|(_, it)| it.flags & IN_USE == 0);
        let decoded: Vec<(i32, u64)> = listed
            .iter()
            .filter_map(|(_, it)| Some((it.order_count, references.timestamp(it.surface)?)))
            .collect();
        for (at, it) in listed {
            let sets = [
                (PICTURE_HEVC_RPS_ST_CURR_BEFORE, &mut dpb.before),
                (PICTURE_HEVC_RPS_ST_CURR_AFTER, &mut dpb.after),
                (PICTURE_HEVC_RPS_LT_CURR, &mut dpb.long_term),
            ];
            let uses = sets.iter().filter(|(flag, _)| it.flags & flag != 0).count();
            hold(&[uses <= 1], "a picture that is referred to in two ways")?;
            let is_used = uses > 0;
            let timestamp = match references.timestamp(it.surface) {
                Some(timestamp) => timestamp,
                None if !is_used => continue,
                // The picture nearest in time stands in: a wrong patch rather than no picture.
                None => {
                    let nearest = decoded
                        .iter()
                        .min_by_key(|(order, _)| order.abs_diff(it.order_count));
                    dpb.has_stand_in = true;
                    nearest.ok_or(Fault::Reference)?.1
                }
            };
            let place = dpb.entries.len() as u8;
            for (flag, set) in sets {
                if it.flags & flag != 0 {
                    set.push(place);
                }
            }
            dpb.places[at] = Some(place);
            let is_long_term = it.flags & (PICTURE_HEVC_LONG_TERM_REFERENCE | PICTURE_HEVC_RPS_LT_CURR) != 0;
            dpb.entries.push(HevcDpbEntry {
                timestamp,
                flags: if is_long_term {
                    HEVC_DPB_LONG_TERM_REFERENCE
                } else {
                    0
                },
                field_pic: field(it.flags),
                pic_order_cnt_val: it.order_count,
                ..Default::default()
            });
        }
        // A film tells its short-term references from the nearest to the farthest (7.4.8), and
        // libva's list has lost that order. For the long-term ones: `order_long_term`.
        let order = |place: &u8| dpb.entries[*place as usize].pic_order_cnt_val;
        dpb.before.sort_by_key(|it| std::cmp::Reverse(order(it)));
        dpb.after.sort_by_key(order);
        Ok(dpb)
    }

    /// Puts the long-term ones in the order in which the slice's header names them (7.4.7.1, 8.3.2):
    /// first those that it takes from the film's sequence, then its own. libva does not carry the
    /// sequence's. The slice's first list shows their order, unless it was changed.
    fn order_long_term(&mut self, named: &[Named], slice: Option<&SliceParametersHevc>) {
        // What stands after the entries in use may be left from another slice.
        let list = slice.map_or(&[][..], |it| {
            let last = it.num_ref_idx_l0_active_minus1 as usize;
            it.lists[0].get(..=last).unwrap_or(&it.lists[0])
        });
        let mut left = std::mem::take(&mut self.long_term);
        let own: Vec<u8> = named
            .iter()
            .filter_map(|name| {
                let is_it = |place: &u8| name.is(self.entries[*place as usize].pic_order_cnt_val);
                Some(left.remove(left.iter().position(is_it)?))
            })
            .collect();
        let listed = |place: &u8| {
            let is_it = |from: &u8| self.places.get(*from as usize) == Some(&Some(*place));
            list.iter().position(is_it).unwrap_or(usize::MAX)
        };
        left.sort_by_key(listed);
        left.extend(own);
        self.long_term = left;
    }

    /// The pictures this one may refer to (7.4.7.2, NumPicTotalCurr).
    fn used(&self) -> usize {
        self.before.len() + self.after.len() + self.long_term.len()
    }
}

fn filled<T: Copy + Default, const N: usize>(from: &[T]) -> [T; N] {
    let mut out = [T::default(); N];
    out.iter_mut().zip(from).for_each(|(to, from)| *to = *from);
    out
}

fn decode_params(picture: &PictureParametersHevc, dpb: &Dpb, first: &SentSlice) -> HevcDecodeParams {
    HevcDecodeParams {
        pic_order_cnt_val: picture.current.order_count,
        short_term_ref_pic_set_size: first.header.short_term_bits,
        long_term_ref_pic_set_size: first.header.long_term_bits,
        num_active_dpb_entries: dpb.entries.len() as u8,
        num_poc_st_curr_before: dpb.before.len() as u8,
        num_poc_st_curr_after: dpb.after.len() as u8,
        num_poc_lt_curr: dpb.long_term.len() as u8,
        poc_st_curr_before: filled(&dpb.before),
        poc_st_curr_after: filled(&dpb.after),
        poc_lt_curr: filled(&dpb.long_term),
        num_delta_pocs_of_ref_rps_idx: first.header.pictures_of_base_set,
        dpb: filled(&dpb.entries),
        flags: flags(&[
            (bit(picture.slice_parsing_fields, 11), HEVC_DECODE_IRAP_PIC),
            (bit(picture.slice_parsing_fields, 12), HEVC_DECODE_IDR_PIC),
            (
                first.header.drops_earlier_pictures,
                HEVC_DECODE_NO_OUTPUT_OF_PRIOR,
            ),
        ]),
        ..Default::default()
    }
}

fn whole(bytes: usize) -> Result<u32, Fault> {
    u32::try_from(bytes).map_err(|_| Fault::Broken("a slice's size"))
}

struct SentSlice<'a> {
    sent: SliceParametersHevc,
    /// The slice's unit (7.3.1.1), its two header bytes first.
    nal: &'a [u8],
    header: Header,
}

impl<'a> SentSlice<'a> {
    fn new(slice: &'a Slice, picture: &PictureParametersHevc, dpb: &Dpb) -> Result<Self, Fault> {
        let sent: SliceParametersHevc =
            read(&slice.parameters).ok_or(Fault::Broken("a slice's parameters"))?;
        if sent.slice_data_flag != SLICE_DATA_FLAG_ALL {
            return Err(Fault::NotOffered("slices in several pieces"));
        }
        let from = sent.slice_data_offset as usize;
        let nal = from
            .checked_add(sent.slice_data_size as usize)
            .and_then(|to| slice.data.get(from..to))
            .ok_or(Fault::Broken("a slice outside its data"))?;
        // Players leave the zeros that a film may put before the next start code; a unit itself
        // never ends with one (7.4.2).
        let end = nal.iter().rposition(|it| *it != 0).map_or(0, |last| last + 1);
        let nal = &nal[..end];
        let header = Header::read(nal, picture, dpb.used())?;
        hold(&[header.address == sent.slice_segment_address], "a slice's place")?;
        hold(&[header.size < nal.len()], "a slice without its data")?;
        Ok(SentSlice { sent, nal, header })
    }

    /// What a dependent slice says for itself. All else is as in the slice before it that is not
    /// dependent (7.4.7.1), whatever the player left in the fields.
    fn dependent_parameters(
        &self,
        before: &HevcSliceParams,
        prefix: usize,
    ) -> Result<HevcSliceParams, Fault> {
        Ok(HevcSliceParams {
            bit_size: whole((prefix + self.nal.len()).saturating_mul(8))?,
            data_byte_offset: whole(prefix + self.header.size)?,
            num_entry_point_offsets: whole(self.header.entry_points.len())?,
            nal_unit_type: self.header.unit_type,
            nuh_temporal_id_plus1: self.header.temporal_id_plus1,
            slice_segment_addr: self.sent.slice_segment_address,
            // Of its own header, which has neither.
            short_term_ref_pic_set_size: 0,
            long_term_ref_pic_set_size: 0,
            flags: before.flags | HEVC_SLICE_DEPENDENT_SLICE_SEGMENT,
            ..*before
        })
    }

    /// What the format allows for the numbers that are handed on as they are (7.4.7.1).
    fn check(&self, picture: &PictureParametersHevc, has_references: bool) -> Result<(), Fault> {
        let sent = &self.sent;
        let quantizer = 26 + picture.init_qp_minus26 as i32 + sent.slice_qp_delta as i32;
        let colour = [
            (picture.pps_cb_qp_offset, sent.slice_cb_qp_offset),
            (picture.pps_cr_qp_offset, sent.slice_cr_qp_offset),
        ];
        let offsets = -12..=12;
        let is_colour_so = colour.iter().all(|(all, own)| {
            offsets.contains(&(*own as i32)) && offsets.contains(&(*all as i32 + *own as i32))
        });
        hold(
            &[(least_quantizer(picture)..=51).contains(&quantizer), is_colour_so],
            "a slice's quantizers",
        )?;
        hold(
            &[
                (-6..=6).contains(&sent.slice_beta_offset_div2),
                (-6..=6).contains(&sent.slice_tc_offset_div2),
                !has_references || sent.five_minus_max_num_merge_cand <= 4,
            ],
            "a slice's parameters",
        )
    }

    fn weights(&self) -> Result<HevcWeights, Fault> {
        let sent = &self.sent;
        let brightness = sent.luma_log2_weight_denom as i32;
        let colour = brightness + sent.delta_chroma_log2_weight_denom as i32;
        hold(
            &[(0..=7).contains(&brightness), (0..=7).contains(&colour)],
            "a slice's weights",
        )?;
        Ok(HevcWeights {
            delta_luma_weight_l0: filled(&sent.delta_luma_weight_l0),
            luma_offset_l0: filled(&sent.luma_offset_l0),
            delta_chroma_weight_l0: filled(&sent.delta_chroma_weight_l0),
            chroma_offset_l0: filled(&sent.chroma_offset_l0),
            delta_luma_weight_l1: filled(&sent.delta_luma_weight_l1),
            luma_offset_l1: filled(&sent.luma_offset_l1),
            delta_chroma_weight_l1: filled(&sent.delta_chroma_weight_l1),
            chroma_offset_l1: filled(&sent.chroma_offset_l1),
            luma_log2_weight_denom: sent.luma_log2_weight_denom,
            delta_chroma_log2_weight_denom: sent.delta_chroma_log2_weight_denom,
        })
    }

    fn parameters(
        &self,
        picture: &PictureParametersHevc,
        dpb: &Dpb,
        prefix: usize,
    ) -> Result<HevcSliceParams, Fault> {
        let sent = &self.sent;
        let kind = sent.flags >> 2 & 3;
        let is_set = |at| bit(sent.flags, at);
        hold(&[kind <= SLICE_I, kind == self.header.kind], "a slice's type")?;
        // The players repeat the lists for each slice; only the entries in use must be right.
        let list = |list: usize, is_in_use: bool, last: u8| -> Result<[u8; HEVC_DPB_ENTRIES], Fault> {
            let mut out = [0; HEVC_DPB_ENTRIES];
            if is_in_use {
                let entries = sent.lists[list]
                    .get(..=last as usize)
                    .ok_or(Fault::Broken("a slice's lists"))?;
                for (to, from) in out.iter_mut().zip(entries) {
                    let place = dpb.places.get(*from as usize).copied().flatten();
                    *to = place.ok_or(Fault::Broken("a slice's lists"))?;
                }
            }
            Ok(out)
        };
        let has_first = kind == SLICE_P || kind == SLICE_B;
        let has_second = kind == SLICE_B;
        let last = [
            sent.num_ref_idx_l0_active_minus1,
            sent.num_ref_idx_l1_active_minus1,
        ];
        // The picture that motion is taken over from: one of the list that the slice names.
        let collocated_ref_idx = if has_first && is_set(10) {
            let from_second = has_second && !is_set(12);
            hold(
                &[sent.collocated_ref_idx <= last[from_second as usize]],
                "the picture that a slice takes motion from",
            )?;
            sent.collocated_ref_idx
        } else {
            0
        };
        self.check(picture, has_first)?;
        // Without weights the player need not write them.
        let has_weights = bit(picture.pic_fields, if has_second { 12 } else { 11 }) && has_first;
        let weights = if has_weights {
            self.weights()?
        } else {
            HevcWeights::default()
        };
        Ok(HevcSliceParams {
            bit_size: whole((prefix + self.nal.len()).saturating_mul(8))?,
            data_byte_offset: whole(prefix + self.header.size)?,
            num_entry_point_offsets: whole(self.header.entry_points.len())?,
            nal_unit_type: self.header.unit_type,
            nuh_temporal_id_plus1: self.header.temporal_id_plus1,
            slice_type: kind as u8,
            colour_plane_id: (sent.flags >> 4 & 3) as u8,
            slice_pic_order_cnt: picture.current.order_count,
            num_ref_idx_l0_active_minus1: if has_first { last[0] } else { 0 },
            num_ref_idx_l1_active_minus1: if has_second { last[1] } else { 0 },
            collocated_ref_idx,
            five_minus_max_num_merge_cand: if has_first {
                sent.five_minus_max_num_merge_cand
            } else {
                0
            },
            pic_struct: field(picture.current.flags),
            slice_qp_delta: sent.slice_qp_delta,
            slice_cb_qp_offset: sent.slice_cb_qp_offset,
            slice_cr_qp_offset: sent.slice_cr_qp_offset,
            slice_beta_offset_div2: sent.slice_beta_offset_div2,
            slice_tc_offset_div2: sent.slice_tc_offset_div2,
            slice_segment_addr: sent.slice_segment_address,
            ref_idx_l0: list(0, has_first, last[0])?,
            ref_idx_l1: list(1, has_second, last[1])?,
            short_term_ref_pic_set_size: self.header.short_term_bits,
            long_term_ref_pic_set_size: self.header.long_term_bits,
            weights,
            flags: flags(&[
                (is_set(6), HEVC_SLICE_SAO_LUMA),
                (is_set(7), HEVC_SLICE_SAO_CHROMA),
                // Players leave the last slice's values where a slice has none.
                (has_second && is_set(8), HEVC_SLICE_MVD_L1_ZERO),
                (has_first && is_set(9), HEVC_SLICE_CABAC_INIT),
                (is_set(10), HEVC_SLICE_TEMPORAL_MVP_ENABLED),
                (is_set(11), HEVC_SLICE_DEBLOCKING_FILTER_DISABLED),
                // Without a choice it is the first list (7.4.7.1).
                (
                    !has_second || !is_set(10) || is_set(12),
                    HEVC_SLICE_COLLOCATED_FROM_L0,
                ),
                (is_set(13), HEVC_SLICE_LOOP_FILTER_ACROSS_SLICES_ENABLED),
            ]),
            ..Default::default()
        })
    }
}

/// How a slice's header names a long-term reference of its own: by the lowest bits of its order
/// count, or by all of them.
#[derive(Debug, PartialEq, Eq)]
struct Named {
    order: i32,
    bits: i32,
}

impl Named {
    fn is(&self, order: i32) -> bool {
        order & self.bits == self.order
    }
}

/// What the kernel wants of a slice's header and libva does not carry, or players leave at 0.
#[derive(Debug, Default, PartialEq, Eq)]
struct Header {
    unit_type: u8,
    temporal_id_plus1: u8,
    drops_earlier_pictures: bool,
    /// slice_pic_parameter_set_id.
    picture_set: u8,
    is_dependent: bool,
    /// slice_segment_address: 0 for the first slice only.
    address: u32,
    /// slice_type; 0 for a dependent slice, whose header has none.
    kind: u32,
    /// Bits of st_ref_pic_set() and of the long-term part, as they stand in the header.
    short_term_bits: u16,
    long_term_bits: u16,
    /// Those that the slice refers to and names itself.
    long_term: Vec<Named>,
    /// NumDeltaPocs of the set that this slice's own set is told from (7.4.8).
    pictures_of_base_set: u8,
    entry_points: Vec<u32>,
    /// Bytes from the unit's start to the slice's data, with the bytes added against start codes.
    size: usize,
}

/// Bits that tell `count` values apart (the specification's Ceil(Log2(count))).
fn width_of(count: u32) -> u32 {
    count.max(1).next_power_of_two().trailing_zeros()
}

impl Header {
    /// slice_segment_header() (7.3.6.1), read to its end.
    fn read(nal: &[u8], picture: &PictureParametersHevc, used: usize) -> Result<Header, Fault> {
        let fields = |at| bit(picture.pic_fields, at);
        let slices = |at| bit(picture.slice_parsing_fields, at);
        let mut bits = Bits::new(nal);
        let mut header = Header::default();
        bits.skip(1)?;
        header.unit_type = bits.number(6)? as u8;
        // The slices among the units (table 7-1); the others up to 31 are kept for later.
        if !matches!(header.unit_type, 0..=9 | 16..=21) {
            return Err(Fault::Broken("a unit that is no slice"));
        }
        if bits.number(6)? != 0 {
            return Err(Fault::NotOffered("films in several layers"));
        }
        header.temporal_id_plus1 = bits.number(3)? as u8;
        hold(&[header.temporal_id_plus1 > 0], "a slice's temporal layer")?;
        let is_idr = matches!(header.unit_type, 19 | 20);

        let is_first = bits.flag()?;
        if (16..=23).contains(&header.unit_type) {
            header.drops_earlier_pictures = bits.flag()?;
        }
        header.picture_set = u8::try_from(bits.exp_golomb()?)
            .ok()
            .filter(|it| *it < 64)
            .ok_or(Fault::Broken("a slice's picture parameter set"))?;
        if !is_first {
            header.is_dependent = slices(5) && bits.flag()?;
            let Blocks { width, height, .. } = blocks(picture)?;
            header.address = bits.number(width_of(width * height))?;
            if header.address == 0 || header.address >= width * height {
                return Err(Fault::Broken("a slice's place"));
            }
        }
        if !header.is_dependent {
            bits.skip(picture.num_extra_slice_header_bits as usize)?;
            header.kind = bits.exp_golomb()?;
            if slices(4) {
                bits.skip(1)?;
            }
            let mut has_temporal = false;
            if !is_idr {
                let order_bits = picture.log2_max_pic_order_cnt_lsb_minus4 as usize + 4;
                bits.skip(order_bits)?;
                if bits.flag()? {
                    bits.skip(width_of(picture.num_short_term_ref_pic_sets as u32) as usize)?;
                } else {
                    header.short_term_set(&mut bits, picture)?;
                }
                if slices(1) {
                    let from = bits.position();
                    header.long_term = long_term_set(&mut bits, picture)?;
                    header.long_term_bits = (bits.position() - from) as u16;
                }
                has_temporal = slices(2) && bits.flag()?;
            }
            read_rest(&mut bits, picture, header.kind, has_temporal, used)?;
        }
        if fields(14) || fields(15) {
            let count = bits.exp_golomb()?;
            if count > 0 {
                let size = bits.exp_golomb()?;
                // One for each tile, or for each row of blocks in each column of tiles.
                if size > 31 || count > 20 * blocks(picture)?.height {
                    return Err(Fault::Broken("a slice's entry points"));
                }
                for _ in 0..count {
                    let offset = bits.number(size + 1)?;
                    header.entry_points.push(
                        offset
                            .checked_add(1)
                            .ok_or(Fault::Broken("a slice's entry points"))?,
                    );
                }
            }
        }
        if slices(10) {
            let size = bits.exp_golomb()?;
            hold(&[size <= 256], "a slice's extension")?;
            bits.skip(size as usize * 8)?;
        }
        if !bits.flag()? {
            return Err(Fault::Broken("the end of a slice's header"));
        }
        while bits.position() & 7 != 0 {
            bits.skip(1)?;
        }
        // The slice's data is handed over with its added bytes, so they count in an offset into it.
        let is_counted = !cfg!(feature = "offset-as-read");
        header.size = bits.position() / 8 + if is_counted { bits.removed() } else { 0 };
        Ok(header)
    }

    /// st_ref_pic_set() (7.3.7) of the slice itself. The player says how long it is; the set it
    /// may be told from is one of the film's that libva does not carry, so its size is counted.
    fn short_term_set(&mut self, bits: &mut Bits, picture: &PictureParametersHevc) -> Result<(), Fault> {
        const WHAT: Fault = Fault::Broken("a slice's reference set");
        self.short_term_bits = u16::try_from(picture.st_rps_bits).map_err(|_| WHAT)?;
        let end = bits.position() + picture.st_rps_bits as usize;
        if picture.num_short_term_ref_pic_sets > 0 && bits.flag()? {
            bits.exp_golomb()?;
            bits.skip(1)?;
            bits.exp_golomb()?;
            let mut entries = 0u8;
            while bits.position() < end {
                // used_by_curr_pic_flag, and use_delta_flag where it is not set.
                if !bits.flag()? {
                    bits.skip(1)?;
                }
                entries = entries.checked_add(1).ok_or(WHAT)?;
            }
            self.pictures_of_base_set = entries.checked_sub(1).ok_or(WHAT)?;
        }
        bits.skip(end.checked_sub(bits.position()).ok_or(WHAT)?)?;
        Ok(())
    }
}

fn long_term_set(bits: &mut Bits, picture: &PictureParametersHevc) -> Result<Vec<Named>, Fault> {
    let order_bits = picture.log2_max_pic_order_cnt_lsb_minus4 as u32 + 4;
    let lowest = (1i32 << order_bits) - 1;
    let current = picture.current.order_count;
    let known = picture.num_long_term_ref_pic_sps as u32;
    let from_film = if known > 0 { bits.exp_golomb()? } else { 0 };
    let own = bits.exp_golomb()?;
    // At most 32 in the film (7.4.3.2.1), and no picture has more references than 16.
    if from_film > 32 || own > 32 {
        return Err(Fault::Broken("a slice's long-term references"));
    }
    let mut named = Vec::new();
    let mut cycles = 0i32;
    for at in 0..from_film + own {
        let mut name = None;
        if at < from_film {
            bits.skip(width_of(known) as usize)?;
        } else {
            let order = bits.number(order_bits)? as i32;
            name = bits.flag()?.then_some(Named { order, bits: lowest });
        }
        // DeltaPocMsbCycleLt (7-52): counted on from the one before, in each of the two parts.
        if at == from_film {
            cycles = 0;
        }
        if bits.flag()? {
            cycles = cycles.wrapping_add(bits.exp_golomb()? as i32);
            if let Some(it) = &mut name {
                let above = current.wrapping_sub(cycles.wrapping_shl(order_bits));
                it.order |= above & !lowest;
                it.bits = !0;
            }
        }
        named.extend(name);
    }
    Ok(named)
}

/// From the filter flags to the loop filter: read only to find where the entry points start.
fn read_rest(
    bits: &mut Bits,
    picture: &PictureParametersHevc,
    kind: u32,
    has_temporal: bool,
    used: usize,
) -> Result<(), Fault> {
    let fields = |at| bit(picture.pic_fields, at);
    let slices = |at| bit(picture.slice_parsing_fields, at);
    let mut has_offsets = false;
    if slices(7) {
        has_offsets = bits.flag()?;
        has_offsets |= bits.flag()?;
    }
    if kind == SLICE_P || kind == SLICE_B {
        let is_double = kind == SLICE_B;
        let mut last = [
            picture.num_ref_idx_l0_default_active_minus1 as u32,
            picture.num_ref_idx_l1_default_active_minus1 as u32,
        ];
        if bits.flag()? {
            last[0] = bits.exp_golomb()?;
            if is_double {
                last[1] = bits.exp_golomb()?;
            }
        }
        if last.iter().any(|it| *it > 14) {
            return Err(Fault::Broken("the length of a slice's lists"));
        }
        let lists = if is_double { &last[..] } else { &last[..1] };
        if slices(0) && used > 1 {
            for last in lists {
                if bits.flag()? {
                    bits.skip((*last as usize + 1) * width_of(used as u32) as usize)?;
                }
            }
        }
        if is_double {
            bits.skip(1)?;
        }
        if slices(3) {
            bits.skip(1)?;
        }
        if has_temporal {
            let from_first = !is_double || bits.flag()?;
            if last[if from_first { 0 } else { 1 }] > 0 {
                bits.exp_golomb()?;
            }
        }
        if fields(if is_double { 12 } else { 11 }) {
            bits.exp_golomb()?;
            bits.signed_exp_golomb()?;
            for last in lists {
                let count = *last as usize + 1;
                let mut numbers = 0;
                for each in [2, 4] {
                    for _ in 0..count {
                        numbers += if bits.flag()? { each } else { 0 };
                    }
                }
                for _ in 0..numbers {
                    bits.signed_exp_golomb()?;
                }
            }
        }
        bits.exp_golomb()?;
    }
    bits.signed_exp_golomb()?;
    if slices(6) {
        bits.signed_exp_golomb()?;
        bits.signed_exp_golomb()?;
    }
    let mut is_unfiltered = slices(9);
    if slices(8) && bits.flag()? {
        is_unfiltered = bits.flag()?;
        if !is_unfiltered {
            bits.signed_exp_golomb()?;
            bits.signed_exp_golomb()?;
        }
    }
    if fields(16) && (has_offsets || !is_unfiltered) {
        bits.skip(1)?;
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::border::plain::zeroed;
    use crate::recording::Writer;
    use crate::sent;

    fn film(width: u16, height: u16) -> PictureParametersHevc {
        let mut picture: PictureParametersHevc = zeroed();
        picture.pic_width_in_luma_samples = width;
        picture.pic_height_in_luma_samples = height;
        picture.log2_diff_max_min_luma_coding_block_size = 3;
        picture.pic_fields = 1;
        picture
    }

    #[test]
    fn a_header_is_read_to_its_data() {
        let mut picture = film(1920, 1080);
        picture.pic_fields |= 1 << 15;
        picture.slice_parsing_fields = 1 << 1 | 1 << 2 | 1 << 7;
        picture.num_short_term_ref_pic_sets = 2;
        // 1 (told from another set), 1 back, sign, difference of 1, then three entries.
        let own_set = [(1, 1), (1, 1), (0, 1), (1, 1), (1, 1), (0, 1), (1, 1), (1, 1)];
        picture.st_rps_bits = own_set.len() as u32;
        let start = Writer::default().bits(0, 1).bits(1, 6).bits(0, 6).bits(1, 3);
        // First slice, parameter set 0, P, order 5, a set of its own.
        let mut slice = start.bits(1, 1).golomb(0).golomb(SLICE_P).bits(5, 4).bits(0, 1);
        for (value, count) in own_set {
            slice = slice.bits(value, count);
        }
        // One long-term picture (its count, order, use, and no more), motion from earlier
        // pictures, both offsets, the usual lists, merging, the quantizer.
        let slice = slice
            .golomb(1)
            .bits(9, 4)
            .bits(1, 1)
            .bits(0, 1)
            .bits(1, 1)
            .bits(3, 2);
        let slice = slice.bits(0, 1).golomb(0).golomb(0);
        // Two entry points of 8 bits each, 10 and 200.
        let nal = slice.golomb(2).golomb(7).bits(9, 8).bits(199, 8).end();
        let header = Header::read(&nal, &picture, 1).unwrap();
        assert_eq!((header.short_term_bits, header.long_term_bits), (8, 9));
        // Entries: used; not used, with a second flag; used. One more than the pictures.
        assert_eq!(header.pictures_of_base_set, 2);
        assert_eq!(header.entry_points, [10, 200]);
        assert_eq!(header.size, nal.len());
        // Cut anywhere, it is an error.
        for end in 0..nal.len() {
            assert!(Header::read(&nal[..end], &picture, 1).is_err());
        }
    }

    #[test]
    fn the_start_gives_a_sequence_of_the_films_size() {
        let controls = [
            HEVC_SPS,
            HEVC_PPS,
            HEVC_DECODE_PARAMS,
            HEVC_DECODE_MODE,
            HEVC_START_CODE,
        ];
        let decoder = crate::recording::decoder(&controls, 1);
        let film = Film {
            profile: PROFILE_HEVC_MAIN10,
            width: 1918,
            height: 1080,
            depth: 10,
        };
        let opened = Hevc::default().start(&decoder, &film).unwrap();
        // A request that tries the decoder's two files gets the sequence and nothing else.
        assert_eq!(opened.sequence.id, HEVC_SPS);
        assert_eq!(
            opened.ways.iter().map(|it| it.id).collect::<Vec<_>>(),
            [HEVC_DECODE_MODE, HEVC_START_CODE]
        );
        let sps: HevcSps = read(&opened.sequence.value).unwrap();
        assert_eq!(
            (sps.pic_width_in_luma_samples, sps.pic_height_in_luma_samples),
            (1920, 1080)
        );
        assert_eq!((sps.bit_depth_luma_minus8, sps.chroma_format_idc), (2, 1));
        let deep = Film { depth: 12, ..film };
        assert_eq!(Hevc::default().start(&decoder, &deep), Err(Refusal::Profile));
        assert!(matches!(
            Hevc::default().start(&Abilities::default(), &film),
            Err(Refusal::Decoder(_))
        ));
    }

    #[test]
    fn a_profile_that_the_decoder_does_not_list_is_refused() {
        let controls = [
            HEVC_SPS,
            HEVC_PPS,
            HEVC_DECODE_PARAMS,
            HEVC_DECODE_MODE,
            HEVC_START_CODE,
        ];
        let film = Film {
            profile: PROFILE_HEVC_MAIN10,
            width: 640,
            height: 480,
            depth: 10,
        };
        let mut decoder = crate::recording::decoder(&controls, 1);
        assert!(Hevc::default().start(&decoder, &film).is_ok());
        let menu = |choices: &[i64]| crate::formats::Ability {
            choices: choices.to_vec(),
            ..Default::default()
        };
        decoder.controls.insert(HEVC_PROFILE, menu(&[HEVC_PROFILE_MAIN]));
        assert_eq!(Hevc::default().start(&decoder, &film), Err(Refusal::Profile));
        let both = menu(&[HEVC_PROFILE_MAIN, HEVC_PROFILE_MAIN_10]);
        decoder.controls.insert(HEVC_PROFILE, both);
        assert!(Hevc::default().start(&decoder, &film).is_ok());
    }

    #[test]
    fn slices_go_one_by_one_only_where_the_decoder_takes_them_so() {
        let film = Film {
            profile: PROFILE_HEVC_MAIN,
            width: 640,
            height: 480,
            depth: 8,
        };
        let mode = |choices: &[i64], entries: u32| {
            let controls = [
                HEVC_SPS,
                HEVC_PPS,
                HEVC_DECODE_PARAMS,
                HEVC_DECODE_MODE,
                HEVC_START_CODE,
                HEVC_SLICE_PARAMS,
            ];
            let mut decoder = crate::recording::decoder(&controls, entries);
            decoder.controls.get_mut(&HEVC_DECODE_MODE).unwrap().choices = choices.to_vec();
            let mut format = Hevc::default();
            let opened = format.start(&decoder, &film).unwrap();
            let mode = opened.ways.iter().find(|it| it.id == HEVC_DECODE_MODE).unwrap();
            assert_eq!(
                format.takes_pictures,
                mode.value == bytes(&(DECODE_MODE_FRAME_BASED as i32))
            );
            format.takes_pictures
        };
        let both = [DECODE_MODE_SLICE_BASED, DECODE_MODE_FRAME_BASED];
        // A film may have 600 slices in a picture, and may have them late.
        assert!(mode(&both, 600));
        assert!(!mode(&both, 599));
        assert!(!mode(&both, 1));
        assert!(mode(&both[1..], 1));
        assert!(!mode(&both[..1], 16));
    }

    #[test]
    fn the_last_tile_is_what_is_left() {
        let mut out = [0; 4];
        tiles(&mut out, 2, &[9, 4, 99], 30).unwrap();
        assert_eq!(out, [9, 4, 14, 0]);
        assert!(tiles(&mut out, 2, &[9, 19, 0], 30).is_err());
        assert!(tiles(&mut out, 4, &[0; 8], 30).is_err());
    }

    #[test]
    fn scaling_lists_stay_in_rows() {
        let mut picture = film(64, 64);
        picture.pic_fields |= 1 << 4;
        let matrix: Vec<u8> = (0..std::mem::size_of::<MatrixHevc>())
            .map(|it| it as u8)
            .collect();
        let sent = Sent {
            matrix: Some(matrix.clone()),
            ..Default::default()
        };
        let format = Hevc {
            takes_matrix: true,
            ..Default::default()
        };
        let given = format.matrix(&picture, &sent).unwrap().unwrap();
        assert_eq!(given.list_4x4.concat(), matrix[..96]);
        assert_eq!(given.list_8x8.concat(), matrix[96..480]);
        assert_eq!(given.list_32x32.concat(), matrix[864..992]);
    }

    #[test]
    fn a_missing_reference_is_replaced_by_the_nearest() {
        let mut picture = film(64, 64);
        for it in &mut picture.references {
            it.surface = INVALID_SURFACE;
        }
        for (at, (surface, order)) in [(7, 4), (8, 8), (9, 9)].into_iter().enumerate() {
            picture.references[at] = PictureHevc {
                surface,
                order_count: order,
                flags: PICTURE_HEVC_RPS_ST_CURR_BEFORE,
                reserved: [0; 4],
            };
        }
        let dpb = Dpb::new(&picture, &References::new([(7, 700), (8, 800)])).unwrap();
        assert_eq!(
            dpb.entries.iter().map(|it| it.timestamp).collect::<Vec<_>>(),
            [700, 800, 800]
        );
        // From the nearest to the farthest, wherever the player listed them.
        assert_eq!(dpb.before, [2, 1, 0]);
        assert_eq!(
            Dpb::new(&picture, &References::default()).err(),
            Some(Fault::Reference)
        );
    }

    fn listed(pictures: &[(u32, i32, u32)]) -> PictureParametersHevc {
        let mut picture = film(64, 64);
        for it in &mut picture.references {
            it.surface = INVALID_SURFACE;
        }
        for (to, (surface, order_count, flags)) in picture.references.iter_mut().zip(pictures) {
            *to = PictureHevc {
                surface: *surface,
                order_count: *order_count,
                flags: *flags,
                reserved: [0; 4],
            };
        }
        picture
    }

    #[test]
    fn earlier_references_go_from_the_nearest_to_the_farthest() {
        let before = PICTURE_HEVC_RPS_ST_CURR_BEFORE;
        let picture = listed(&[(1, 0, before), (2, 3, before), (3, 2, before)]);
        let references = References::new([(1, 10), (2, 20), (3, 30)]);
        assert_eq!(Dpb::new(&picture, &references).unwrap().before, [1, 2, 0]);
    }

    #[test]
    fn later_references_go_from_the_nearest_to_the_farthest() {
        let after = PICTURE_HEVC_RPS_ST_CURR_AFTER;
        let picture = listed(&[(1, 8, after), (2, 5, after), (3, 6, after)]);
        let references = References::new([(1, 10), (2, 20), (3, 30)]);
        assert_eq!(Dpb::new(&picture, &references).unwrap().after, [1, 2, 0]);
    }

    #[test]
    fn a_film_without_tiles_is_evenly_spaced() {
        let mut picture = film(640, 480);
        let spacing =
            |it: &PictureParametersHevc| picture_set(it, 0).unwrap().flags & HEVC_PPS_UNIFORM_SPACING;
        assert_eq!(spacing(&picture), HEVC_PPS_UNIFORM_SPACING);
        picture.pic_fields |= 1 << 14;
        assert_eq!(spacing(&picture), 0);
    }

    #[test]
    fn zeros_after_a_slice_are_not_part_of_it() {
        let picture = listed(&[]);
        let dpb = Dpb::new(&picture, &References::default()).unwrap();
        // First slice of an IDR picture: keeps the earlier ones, parameter set 0, I, no quantizer
        // change. Then its data.
        let start = Writer::default().bits(0, 1).bits(20, 6).bits(0, 6).bits(1, 3);
        let mut nal = start.bits(1, 1).bits(0, 1).golomb(0).golomb(2).golomb(0).end();
        nal.extend([0x12, 0, 0x80]);
        let size = nal.len();
        let sent = |data: Vec<u8>| {
            // Its first field is the size of the data.
            let mut parameters = vec![0; std::mem::size_of::<SliceParametersHevc>()];
            parameters[..4].copy_from_slice(&(data.len() as u32).to_le_bytes());
            Slice {
                parameters,
                data: data.into(),
            }
        };
        for zeros in 0..3 {
            nal.resize(size + zeros, 0);
            let slice = sent(nal.clone());
            assert_eq!(SentSlice::new(&slice, &picture, &dpb).unwrap().nal.len(), size);
        }
        assert!(SentSlice::new(&sent(vec![0; 8]), &picture, &dpb).is_err());
    }
    const ALL: [u32; 8] = [
        HEVC_SPS,
        HEVC_PPS,
        HEVC_SLICE_PARAMS,
        HEVC_SCALING_MATRIX,
        HEVC_DECODE_PARAMS,
        HEVC_DECODE_MODE,
        HEVC_START_CODE,
        HEVC_ENTRY_POINT_OFFSETS,
    ];

    /// A picture of two blocks of 64 without references, whose slices may be dependent ones.
    fn two_blocks() -> Vec<u8> {
        let mut picture = sent!(PictureParametersHevc {
            pic_width_in_luma_samples: 128,
            pic_height_in_luma_samples: 64,
            log2_diff_max_min_luma_coding_block_size: 3,
            pic_fields: 1,
            slice_parsing_fields: 1 << 5,
        });
        let references = std::mem::offset_of!(PictureParametersHevc, references);
        let end = std::mem::offset_of!(PictureParametersHevc, pic_width_in_luma_samples);
        picture[references..end].fill(0xff);
        picture
    }

    /// An intra slice of an IDR picture. `at`: its block, and whether it is a dependent one; `None`
    /// for the first slice.
    fn slice(picture_set: u32, at: Option<(u32, bool)>) -> Slice {
        let start = Writer::default().bits(0, 1).bits(20, 6).bits(0, 6).bits(1, 3);
        let start = start.bits(at.is_none() as u32, 1).bits(0, 1).golomb(picture_set);
        let (block, is_dependent) = at.unwrap_or_default();
        let start = match at {
            Some(_) => start.bits(is_dependent as u32, 1).bits(block, 1),
            None => start,
        };
        // Its type and its quantizer, which a dependent one does not have.
        let start = if is_dependent {
            start
        } else {
            start.golomb(2).golomb(9)
        };
        let mut data = start.end();
        data.push(0x80);
        let size = data.len() as u32;
        // The player leaves a dependent one's other fields at 0, which would be a B slice.
        let parameters = if is_dependent {
            sent!(SliceParametersHevc {
                slice_data_size: size,
                slice_segment_address: block,
                flags: 1 << 1,
            })
        } else {
            sent!(SliceParametersHevc {
                slice_data_size: size,
                slice_segment_address: block,
                flags: 2 << 2 | 1 << 6,
                slice_qp_delta: 5,
            })
        };
        Slice {
            parameters,
            data: data.into(),
        }
    }

    fn translated(slices: Vec<Slice>) -> Result<Vec<Request>, Fault> {
        let film = Film {
            profile: PROFILE_HEVC_MAIN,
            width: 128,
            height: 64,
            depth: 8,
        };
        let mut format = Hevc::default();
        format
            .start(&crate::recording::decoder(&ALL, 600), &film)
            .unwrap();
        let sent = Sent {
            picture: two_blocks(),
            matrix: None,
            slices,
        };
        format.picture(&sent, &References::default())
    }

    fn given<T: crate::border::plain::Readable>(requests: &[Request], id: u32) -> Vec<T> {
        let control = requests[0].controls.iter().find(|it| it.id == id).unwrap();
        let each = control.value.chunks_exact(std::mem::size_of::<T>());
        each.map(|it| read(it).unwrap()).collect()
    }

    #[test]
    fn a_dependent_slice_is_as_the_one_before_it() {
        let requests = translated(vec![slice(0, None), slice(0, Some((1, true)))]).unwrap();
        let [first, second] = given::<HevcSliceParams>(&requests, HEVC_SLICE_PARAMS)[..] else {
            panic!("not two slices");
        };
        assert_eq!((second.slice_type, second.slice_qp_delta), (2, 5));
        assert_eq!((first.slice_segment_addr, second.slice_segment_addr), (0, 1));
        assert_eq!(first.flags & HEVC_SLICE_DEPENDENT_SLICE_SEGMENT, 0);
        assert_eq!(second.flags, first.flags | HEVC_SLICE_DEPENDENT_SLICE_SEGMENT);
        // Alone it says nothing.
        let alone = translated(vec![slice(0, Some((1, true)))]);
        assert!(matches!(alone, Err(Fault::Broken(_))));
    }

    #[test]
    fn the_picture_parameter_set_has_the_number_that_the_slices_name() {
        let both = |one, other| translated(vec![slice(one, None), slice(other, Some((1, false)))]);
        let given: Vec<HevcPps> = given(&both(3, 3).unwrap(), HEVC_PPS);
        assert_eq!(given[0].pic_parameter_set_id, 3);
        assert!(matches!(both(3, 4), Err(Fault::Broken(_))));
        assert!(matches!(both(64, 64), Err(Fault::Broken(_))));
    }

    #[test]
    fn without_a_list_of_slices_start_codes_tell_them_apart() {
        let film = Film {
            profile: PROFILE_HEVC_MAIN,
            width: 128,
            height: 64,
            depth: 8,
        };
        let has_start_codes = |controls: &[u32]| {
            let mut format = Hevc::default();
            let mut decoder = crate::recording::decoder(controls, 600);
            decoder.controls.get_mut(&HEVC_DECODE_MODE).unwrap().choices = vec![DECODE_MODE_FRAME_BASED];
            format.start(&decoder, &film).unwrap();
            format.has_start_codes
        };
        assert!(!has_start_codes(&ALL));
        assert!(has_start_codes(&ALL.map(|it| if it == HEVC_SLICE_PARAMS {
            HEVC_SPS
        } else {
            it
        })));
    }

    #[test]
    fn a_decoder_that_cannot_tell_slices_apart_is_not_opened() {
        // Whole pictures, no list of slices, no start codes: a film may begin with one slice a
        // picture, and fail in the middle.
        let mut decoder = crate::recording::decoder(&ALL, 600);
        decoder.controls.remove(&HEVC_SLICE_PARAMS);
        let opens = |decoder: &Abilities| Hevc::default().start(decoder, &start::FILM).map(|_| ());
        assert_eq!(opens(&decoder), Ok(()));
        decoder.controls.get_mut(&HEVC_START_CODE).unwrap().choices = vec![START_CODE_NONE];
        assert!(matches!(opens(&decoder), Err(Refusal::Decoder(_))));
    }
    mod start {
        include!(concat!(env!("CARGO_MANIFEST_DIR"), "/fuzz/start/hevc.rs"));
    }

    const PICTURE: usize = std::mem::size_of::<PictureParametersHevc>();

    fn played(film: &crate::recording::Recording, slices: u32) -> Vec<Result<Vec<Request>, Fault>> {
        let decoder = crate::recording::decoder(&ALL, slices);
        film.play(&mut Hevc::default(), &decoder).unwrap()
    }

    #[test]
    fn the_fuzz_targets_film_is_translated_whole() {
        let film = start::recording();
        let whole = played(&film, 600);
        let by_slice = played(&film, 1);
        let count = |all: &[Result<Vec<Request>, Fault>]| -> Vec<usize> {
            all.iter().map(|it| it.as_ref().unwrap().len()).collect()
        };
        assert_eq!((count(&whole), count(&by_slice)), (vec![1; 3], vec![2, 1, 1]));
        for (requests, (_, sent)) in by_slice.iter().zip(&film.pictures) {
            for (request, slice) in requests.as_ref().unwrap().iter().zip(&sent.slices) {
                let its: HevcSliceParams = given(std::slice::from_ref(request), HEVC_SLICE_PARAMS)[0];
                // The film has 8 bytes of data after each header, so the header was read to its end.
                assert_eq!(its.data_byte_offset as usize, slice.data.len() - 8);
                assert_eq!(its.num_entry_point_offsets, 1);
            }
        }
        // The last one refers to both others.
        let requests = whole[2].as_ref().unwrap();
        let last: HevcSliceParams = given(requests, HEVC_SLICE_PARAMS)[0];
        assert_eq!(
            (last.ref_idx_l0[..2].to_vec(), last.ref_idx_l1[..2].to_vec()),
            (vec![0, 1], vec![1, 0])
        );
        let decode: HevcDecodeParams = given(requests, HEVC_DECODE_PARAMS)[0];
        assert_eq!((decode.num_poc_st_curr_before, decode.num_poc_lt_curr), (1, 1));
        assert_eq!(decode.dpb[1].flags, HEVC_DPB_LONG_TERM_REFERENCE);
    }

    /// Whether the film's picture is still taken when one number of it is another.
    fn is_taken(picture: usize, change: impl FnOnce(&mut Sent)) -> bool {
        let mut film = start::recording();
        change(&mut film.pictures[picture].1);
        match &played(&film, 600)[picture] {
            Ok(_) => true,
            Err(Fault::Broken(_)) => false,
            Err(other) => panic!("{other:?}"),
        }
    }

    #[test]
    fn numbers_that_the_format_does_not_allow_are_not_handed_on() {
        macro_rules! picture {
            ($field:ident, $value:expr) => {
                is_taken(2, |sent| {
                    let at = std::mem::offset_of!(PictureParametersHevc, $field);
                    let value = $value.to_le_bytes();
                    sent.picture[at..at + value.len()].copy_from_slice(&value);
                })
            };
        }
        macro_rules! slice {
            ($field:ident, $value:expr) => {
                is_taken(2, |sent| {
                    let at = std::mem::offset_of!(SliceParametersHevc, $field);
                    let value = $value.to_le_bytes();
                    sent.slices[0].parameters[at..at + value.len()].copy_from_slice(&value);
                })
            };
        }
        // Each at its limit, and beyond it.
        assert!(picture!(init_qp_minus26, 25i8) && !picture!(init_qp_minus26, 28i8));
        assert!(picture!(init_qp_minus26, -24i8) && !picture!(init_qp_minus26, -25i8));
        assert!(picture!(diff_cu_qp_delta_depth, 3u8) && !picture!(diff_cu_qp_delta_depth, 4u8));
        assert!(picture!(pps_cb_qp_offset, 11i8) && !picture!(pps_cb_qp_offset, 12i8));
        assert!(picture!(pps_beta_offset_div2, 6i8) && !picture!(pps_beta_offset_div2, 7i8));
        assert!(picture!(log2_parallel_merge_level_minus2, 4u8));
        assert!(!picture!(log2_parallel_merge_level_minus2, 5u8));
        assert!(picture!(sps_max_dec_pic_buffering_minus1, 15u8));
        assert!(!picture!(sps_max_dec_pic_buffering_minus1, 16u8));
        assert!(!picture!(log2_max_pic_order_cnt_lsb_minus4, 13u8));
        assert!(!picture!(log2_diff_max_min_transform_block_size, 4u8));
        assert!(!picture!(log2_min_transform_block_size_minus2, 1u8));
        assert!(!picture!(log2_min_transform_block_size_minus2, 200u8));
        assert!(!picture!(max_transform_hierarchy_depth_inter, 5u8));
        assert!(!picture!(pic_width_in_luma_samples, 124u16));

        // B, P and I, and the number that stands for none.
        assert_eq!(
            [0u32, 1, 2, 3].map(|kind| slice!(flags, kind << 2)),
            [true, false, false, false]
        );
        let motion = |index: u8| {
            is_taken(2, |sent| {
                let at = std::mem::offset_of!(SliceParametersHevc, collocated_ref_idx);
                sent.slices[0].parameters[at] = index;
            })
        };
        assert_eq!([0, 1, 2, 0xff].map(motion), [true, true, false, false]);
        assert!(slice!(slice_qp_delta, 25i8) && !slice!(slice_qp_delta, 26i8));
        assert!(slice!(slice_cb_qp_offset, -12i8) && !slice!(slice_cb_qp_offset, -13i8));
        assert!(slice!(slice_tc_offset_div2, -6i8) && !slice!(slice_tc_offset_div2, -7i8));
        assert!(slice!(five_minus_max_num_merge_cand, 4u8));
        assert!(!slice!(five_minus_max_num_merge_cand, 5u8));
        assert!(slice!(luma_log2_weight_denom, 7u8) && !slice!(luma_log2_weight_denom, 8u8));
        assert!(!slice!(delta_chroma_log2_weight_denom, 2i8));
        assert!(!slice!(slice_segment_address, 1u32));
        // One picture as an earlier and as a long-term one.
        assert!(!is_taken(2, |sent| sent.picture[28 + 8] |= PICTURE_HEVC_RPS_LT_CURR as u8));
        // A unit that is no slice; one without a temporal layer; one that ends with its header.
        let unit = |change: fn(&mut Vec<u8>)| {
            is_taken(2, |sent| {
                let mut data = sent.slices[0].data.to_vec();
                change(&mut data);
                let size = data.len() as u32;
                sent.slices[0].parameters[..4].copy_from_slice(&size.to_le_bytes());
                sent.slices[0].data = data.into();
            })
        };
        assert!(unit(|_| ()));
        assert!(!unit(|data| data[0] = 33 << 1));
        assert!(!unit(|data| data[1] = 0));
        assert!(!unit(|data| data.truncate(data.len() - 8)));
        // More slices than any film may have.
        assert!(!is_taken(2, |sent| sent.slices =
            vec![sent.slices[0].clone(); MOST_SLICES + 1]));
        assert_eq!(start::recording().pictures[0].1.picture.len(), PICTURE);
    }

    #[test]
    fn what_is_not_in_use_is_not_handed_on() {
        let mut film = start::recording();
        let sent = &mut film.pictures[2].1;
        // No weights in the film; the slice's header has none then either, so a plain one stands in.
        let mut slice: SliceParametersHevc = read(&sent.slices[0].parameters).unwrap();
        slice.delta_luma_weight_l0 = [7; 15];
        let header = Header {
            kind: SLICE_B,
            ..Default::default()
        };
        let it = SentSlice {
            sent: slice,
            nal: &[],
            header,
        };
        let weights = |fields: u32| {
            let mut picture: PictureParametersHevc = read(&sent.picture).unwrap();
            picture.pic_fields = fields;
            let dpb = Dpb::new(&picture, &References::new([(5, 500), (6, 600)])).unwrap();
            it.parameters(&picture, &dpb, 0).unwrap().weights
        };
        assert_eq!(weights(1 | 1 << 12).delta_luma_weight_l0[0], 7);
        // Weights for P slices only.
        assert_eq!(weights(1 | 1 << 11), HevcWeights::default());
    }

    #[test]
    fn a_field_is_decoded_like_any_picture() {
        let mut film = start::recording();
        // The picture itself, and the first that it refers to.
        for (picture, flags) in [
            (0, PICTURE_HEVC_FIELD_PIC),
            (28, PICTURE_HEVC_BOTTOM_FIELD | PICTURE_HEVC_FIELD_PIC),
        ] {
            film.pictures[2].1.picture[picture + 8] |= flags as u8;
        }
        let requests = played(&film, 600).pop().unwrap().unwrap();
        let slice: HevcSliceParams = given(&requests, HEVC_SLICE_PARAMS)[0];
        let decode: HevcDecodeParams = given(&requests, HEVC_DECODE_PARAMS)[0];
        assert_eq!(
            (slice.pic_struct, decode.dpb[0].field_pic, decode.dpb[1].field_pic),
            (1, 2, 0)
        );
    }
    #[test]
    fn long_term_references_go_as_the_header_names_them() {
        let mut picture: PictureParametersHevc = zeroed();
        picture.current.order_count = 0x250;
        picture.log2_max_pic_order_cnt_lsb_minus4 = 4;
        picture.num_long_term_ref_pic_sps = 4;
        // Two that the film's sequence names. Of its own: one by its lowest bits, one that is not used
        // now, and two by all bits, the second counted on from the first.
        let header = Writer::default()
            .golomb(2)
            .golomb(4)
            .bits(3, 2)
            .bits(0, 1)
            .bits(0, 2)
            .bits(1, 1)
            .golomb(9)
            .bits(0x40, 8)
            .bits(0b10, 2)
            .bits(0x41, 8)
            .bits(0b00, 2)
            .bits(0x20, 8)
            .bits(0b11, 2)
            .golomb(1)
            .bits(0x20, 8)
            .bits(0b11, 2)
            .golomb(1)
            .end();
        let named = long_term_set(&mut Bits::new(&header), &picture).unwrap();
        let by_all = |order| Named { order, bits: !0 };
        assert_eq!(
            named,
            [
                Named {
                    order: 0x40,
                    bits: 0xff
                },
                by_all(0x120),
                by_all(0x20)
            ]
        );

        // As a player lists them, in the order that they lie in its memory.
        let references = [0x20, 0x111, 0x120, 0x240, 0x222];
        for (to, order) in picture.references.iter_mut().zip(references) {
            *to = PictureHevc {
                surface: order as u32,
                order_count: order,
                flags: PICTURE_HEVC_RPS_LT_CURR | PICTURE_HEVC_LONG_TERM_REFERENCE,
                ..zeroed()
            };
        }
        for it in &mut picture.references[references.len()..] {
            it.surface = INVALID_SURFACE;
        }
        let known = References::new(references.map(|it| (it as u32, it as u64)));
        let mut dpb = Dpb::new(&picture, &known).unwrap();
        // The slice's list names the sequence's two first, the later one before the other.
        let mut slice: SliceParametersHevc = zeroed();
        slice.num_ref_idx_l0_active_minus1 = 4;
        slice.lists[0][..5].copy_from_slice(&[4, 1, 3, 2, 0]);
        dpb.order_long_term(&named, Some(&slice));
        assert_eq!(dpb.long_term, [4, 1, 3, 2, 0]);
        // With one entry in use, the others say nothing.
        let mut dpb = Dpb::new(&picture, &known).unwrap();
        slice.num_ref_idx_l0_active_minus1 = 0;
        slice.lists[0][..5].copy_from_slice(&[3, 4, 1, 2, 0]);
        dpb.order_long_term(&named, Some(&slice));
        assert_eq!(dpb.long_term, [1, 4, 3, 2, 0]);
        // Without a list they stay as they were, before the slice's own.
        let mut dpb = Dpb::new(&picture, &known).unwrap();
        dpb.order_long_term(&named, None);
        assert_eq!(dpb.long_term, [1, 4, 3, 2, 0]);
    }

    #[test]
    fn a_slices_flags_are_those_that_its_kind_has() {
        let mut film = start::recording();
        // Motion from the second list, both of these tools: a player leaves them from an earlier slice.
        let left = 1u32 << 8 | 1 << 9;
        for (_, sent) in &mut film.pictures {
            let at = std::mem::offset_of!(SliceParametersHevc, flags);
            for slice in &mut sent.slices {
                let mut flags = u32::from_le_bytes(slice.parameters[at..at + 4].try_into().unwrap());
                flags = (flags | left) & !(1 << 12);
                slice.parameters[at..at + 4].copy_from_slice(&flags.to_le_bytes());
            }
        }
        let theirs = HEVC_SLICE_MVD_L1_ZERO | HEVC_SLICE_CABAC_INIT | HEVC_SLICE_COLLOCATED_FROM_L0;
        let flags: Vec<u64> = played(&film, 600)
            .into_iter()
            .map(|it| given::<HevcSliceParams>(&it.unwrap(), HEVC_SLICE_PARAMS)[0].flags & theirs)
            .collect();
        let of_p = HEVC_SLICE_CABAC_INIT | HEVC_SLICE_COLLOCATED_FROM_L0;
        let of_b = HEVC_SLICE_MVD_L1_ZERO | HEVC_SLICE_CABAC_INIT;
        assert_eq!(flags, [HEVC_SLICE_COLLOCATED_FROM_L0, of_p, of_b]);
    }

    #[test]
    fn pictures_in_use_come_first_and_the_lists_follow_them() {
        let mut film = start::recording();
        // It uses two: one from before it, and a long-term one. The player lists them between thirteen
        // others, one of which is a long-term one too.
        let (_, mut sent) = film.pictures.pop().unwrap();
        let long = PICTURE_HEVC_LONG_TERM_REFERENCE;
        let flags = |at| match at {
            3 => long | PICTURE_HEVC_RPS_LT_CURR,
            6 => long,
            11 => PICTURE_HEVC_RPS_ST_CURR_BEFORE,
            _ => 0,
        };
        let references = std::mem::offset_of!(PictureParametersHevc, references);
        for at in 0..15u32 {
            // Surface 20 has the order 40 and was decoded at 200, and so on.
            let place = references + at as usize * std::mem::size_of::<PictureHevc>();
            for (field, value) in [20 + at, 40 + at, flags(at)].into_iter().enumerate() {
                sent.picture[place + field * 4..][..4].copy_from_slice(&value.to_le_bytes());
            }
        }
        let lists = std::mem::offset_of!(SliceParametersHevc, lists);
        for (at, place) in [(0, 11), (1, 3), (15, 3), (16, 11)] {
            sent.slices[0].parameters[lists + at] = place;
        }
        let known = References::new(std::array::from_fn::<_, 15, _>(|at| {
            (20 + at as u32, 200 + at as u64)
        }));
        let mut format = Hevc::default();
        let decoder = crate::recording::decoder(&ALL, 600);
        format.start(&decoder, &film.film).unwrap();
        let requests = format.picture(&sent, &known).unwrap();

        let decode: HevcDecodeParams = given(&requests, HEVC_DECODE_PARAMS)[0];
        let order = [3, 11, 0, 1, 2, 4, 5, 6, 7, 8, 9, 10, 12, 13, 14];
        assert_eq!(decode.num_active_dpb_entries, 15);
        for (it, from) in decode.dpb.iter().zip(order) {
            let is_long_term = it.flags & HEVC_DPB_LONG_TERM_REFERENCE != 0;
            assert_eq!(
                (it.timestamp, it.pic_order_cnt_val),
                (200 + from, 40 + from as i32)
            );
            assert_eq!(is_long_term, from == 3 || from == 6);
        }
        assert_eq!((decode.num_poc_lt_curr, decode.poc_lt_curr[0]), (1, 0));
        assert_eq!(
            (decode.num_poc_st_curr_before, decode.poc_st_curr_before[0]),
            (1, 1)
        );
        assert_eq!(decode.num_poc_st_curr_after, 0);
        let slice: HevcSliceParams = given(&requests, HEVC_SLICE_PARAMS)[0];
        assert_eq!(
            (slice.ref_idx_l0[..2].to_vec(), slice.ref_idx_l1[..2].to_vec()),
            (vec![1, 0], vec![0, 1])
        );
    }

    #[test]
    fn slices_that_all_name_the_same_bytes_are_refused_before_a_copy() {
        // The first slice of a picture, and data up to a MiB.
        let mut slice = slice(0, None);
        let mut data = slice.data.to_vec();
        data.resize(1 << 20, 1);
        slice.parameters[..4].copy_from_slice(&(data.len() as u32).to_le_bytes());
        slice.data = data.into();
        let film = Film {
            profile: PROFILE_HEVC_MAIN,
            width: 128,
            height: 64,
            depth: 8,
        };
        // Whole pictures, and slice by slice.
        for slices_at_once in [600, 1] {
            let mut format = Hevc::default();
            let decoder = crate::recording::decoder(&ALL, slices_at_once);
            format.start(&decoder, &film).unwrap();
            let mut translate = |count: usize| {
                let sent = Sent {
                    picture: two_blocks(),
                    matrix: None,
                    slices: vec![slice.clone(); count],
                };
                format.picture(&sent, &References::default())
            };
            assert!(translate(1).is_ok());
            assert!(matches!(translate(MOST_SLICES), Err(Fault::Broken(_))));
        }
    }
}
