//! H.264: Constrained Baseline, Main and High, and High 10 where the decoder lists it. Section
//! numbers are those of ITU-T H.264.
//!
//! High 4:2:2 comes after the first try on a Mac: the pictures' memory is 4:2:0 so far.
//!
//! libva leaves out much of what the kernel wants (the reference numbers, what the slice's header
//! says about the order of pictures, the sizes of its parts), so each slice's header is read here
//! to its end. Nothing is remembered from one picture to the next.
#![forbid(unsafe_code)]

use super::{
    fits, Abilities, Control, Fault, Film, Format, Opening, References, Refusal, Request, Sent, Slice,
};
use crate::bits::Bits;
use crate::border::kernel_abi::*;
use crate::border::plain::{bytes, read, zeroed, Writable};
use crate::border::va_abi::*;
use crate::say::say;

pub const PROFILES: &[(i32, &[u8])] = &[
    (PROFILE_H264_CONSTRAINED_BASELINE, &[8]),
    (PROFILE_H264_MAIN, &[8]),
    (PROFILE_H264_HIGH, &[8]),
    (PROFILE_H264_HIGH10, &[8, 10]),
];

/// Interlaced films: the decoder's driver does not take them. Turning this on is not enough:
/// fields also need their own flags and references, and one request a field.
const TAKES_INTERLACED: bool = false;

const START_CODE: [u8; 3] = [0, 0, 1];
const NAL_SLICE: u8 = 1;
const NAL_IDR_SLICE: u8 = 5;

// slice_type, taken modulo 5 (table 7-6); the kernel numbers them the same way.
const SLICE_P: u32 = 0;
const SLICE_B: u32 = 1;
const SLICE_I: u32 = 2;
const SLICE_SP: u32 = 3;
const SLICE_SI: u32 = 4;

/// The levels (table A-1): level_idc, the most macroblocks in a picture, and the most in all the
/// pictures that are kept. Level 1b is left out: it holds no more than level 1.
const LEVELS: [(u8, u32, u32); 19] = [
    (10, 99, 396),
    (11, 396, 900),
    (12, 396, 2_376),
    (13, 396, 2_376),
    (20, 396, 2_376),
    (21, 792, 4_752),
    (22, 1_620, 8_100),
    (30, 1_620, 8_100),
    (31, 3_600, 18_000),
    (32, 5_120, 20_480),
    (40, 8_192, 32_768),
    (41, 8_192, 32_768),
    (42, 8_704, 34_816),
    (50, 22_080, 110_400),
    (51, 36_864, 184_320),
    (52, 36_864, 184_320),
    (60, 139_264, 696_320),
    (61, 139_264, 696_320),
    (62, 139_264, 696_320),
];

#[derive(Default)]
pub struct H264 {
    film: Option<Film>,
    /// The decoder takes one slice at a time and wants it described.
    is_by_slice: bool,
    takes_matrix: bool,
    takes_weights: bool,
    /// The bytes that one of the decoder's buffers holds.
    room: usize,
    /// A picture was missing, and another one stood in for it. Said once a film.
    had_stand_in: bool,
}

impl Format for H264 {
    fn start(&mut self, decoder: &Abilities, film: &Film) -> Result<Opening, Refusal> {
        film.check()?;
        let is_ours = PROFILES
            .iter()
            .any(|(profile, depths)| *profile == film.profile && depths.contains(&film.depth));
        let listed = match film.profile {
            PROFILE_H264_CONSTRAINED_BASELINE => H264_PROFILE_CONSTRAINED_BASELINE,
            PROFILE_H264_MAIN => H264_PROFILE_MAIN,
            PROFILE_H264_HIGH => H264_PROFILE_HIGH,
            _ => H264_PROFILE_HIGH_10,
        };
        // High 10 only where the decoder says so. For the others, one that does not say is tried.
        let is_listed = match decoder.takes(H264_PROFILE, listed) {
            Some(takes) => takes,
            None => film.profile != PROFILE_H264_HIGH10,
        };
        if !is_ours || !is_listed {
            return Err(Refusal::Profile);
        }
        if [H264_SPS, H264_PPS, H264_DECODE_PARAMS]
            .iter()
            .any(|it| !decoder.has(*it))
        {
            return Err(Refusal::Decoder("H.264's parameter sets"));
        }
        let has_high_tools = matches!(film.profile, PROFILE_H264_HIGH | PROFILE_H264_HIGH10);
        self.takes_matrix = decoder.has(H264_SCALING_MATRIX);
        if has_high_tools && !self.takes_matrix {
            return Err(Refusal::Decoder("H.264's scaling matrices"));
        }

        // Constrained Baseline has no weighted prediction.
        let has_weights = film.profile == PROFILE_H264_CONSTRAINED_BASELINE || decoder.has(H264_PRED_WEIGHTS);
        // A decoder that takes whole pictures gets no description of the slices: only start
        // codes tell it where one begins.
        let by_picture = decoder.offers(H264_DECODE_MODE, DECODE_MODE_FRAME_BASED)
            && decoder.offers(H264_START_CODE, START_CODE_ANNEX_B);
        // Slices one by one go without start codes: `header_bit_size` leaves one out, and no
        // decoder here shows whether it should.
        let by_slice = decoder.offers(H264_DECODE_MODE, DECODE_MODE_SLICE_BASED)
            && decoder.offers(H264_START_CODE, START_CODE_NONE)
            && decoder.has(H264_SLICE_PARAMS)
            && has_weights;
        // Whole pictures, unless the test asks for slices one by one.
        let mode = match (by_picture && !(by_slice && cfg!(feature = "by-slice")), by_slice) {
            (true, _) => DECODE_MODE_FRAME_BASED,
            (false, true) => DECODE_MODE_SLICE_BASED,
            (false, false) => return Err(Refusal::Decoder("a way to hand over H.264's slices")),
        };
        self.is_by_slice = mode == DECODE_MODE_SLICE_BASED;
        self.takes_weights = decoder.has(H264_PRED_WEIGHTS);
        self.room = decoder.room;
        let start_code = if self.is_by_slice {
            START_CODE_NONE
        } else {
            START_CODE_ANNEX_B
        };
        self.film = Some(*film);
        Ok(Opening {
            ways: vec![
                control(H264_DECODE_MODE, &(mode as i32)),
                control(H264_START_CODE, &(start_code as i32)),
            ],
            sequence: control(H264_SPS, &plain_sequence(film)),
        })
    }

    fn picture(&mut self, sent: &Sent, references: &References) -> Result<Vec<Request>, Fault> {
        let film = self.film.ok_or(Fault::Broken("a picture before the start"))?;
        let picture: PictureParametersH264 =
            read(&sent.picture).ok_or(Fault::Broken("the picture's parameters"))?;
        let sps = sequence(&picture, &film)?;
        let slices = sent
            .slices
            .iter()
            .map(|it| SentSlice::new(it, &picture, &sps))
            .collect::<Result<Vec<_>, _>>()?;
        let first = slices.first().ok_or(Fault::Broken("a picture without slices"))?;
        // The sequence's size in macroblocks bounds the slices: each has one or more (7.4.3).
        if slices.len() > macroblocks(&sps) as usize {
            return Err(Fault::Broken("more slices than the picture has room for"));
        }
        // 7.4.3 and 7.4.1: these are the same in all slices of a picture.
        if slices
            .iter()
            .any(|it| it.header.of_picture() != first.header.of_picture())
        {
            return Err(Fault::Broken("slices that are not of one picture"));
        }
        // Constrained Baseline is taken without the control; a film of it that has weights all
        // the same must not reach the queue with one.
        if self.is_by_slice && !self.takes_weights && slices.iter().any(|it| it.header.weights.is_some()) {
            return Err(Fault::NotOffered("weighted prediction"));
        }
        let matrix = self.matrix(&picture, sent)?;
        let pps = picture_set(&picture, &slices, matrix.is_some())?;
        let is_intra = slices.iter().all(|it| it.header.kind == SLICE_I);
        let dpb = Dpb::new(&picture, references, first.header.frame_num, &sps, is_intra)?;
        if dpb.has_stand_in && !self.had_stand_in {
            self.had_stand_in = true;
            say(format_args!(
                "a picture that was never decoded is referred to: the nearest stands in"
            ));
        }
        let decode = decode_params(&picture, &dpb, &slices);

        let shared = || {
            let mut controls = vec![
                control(H264_SPS, &sps),
                control(H264_PPS, &pps),
                control(H264_DECODE_PARAMS, &decode),
            ];
            controls.extend(matrix.iter().map(|it| control(H264_SCALING_MATRIX, it)));
            controls
        };
        let prefix: &[u8] = if self.is_by_slice { &[] } else { &START_CODE };
        fits(slices.iter().map(|it| prefix.len() + it.nal.len()), self.room)?;
        if !self.is_by_slice {
            let data = slices.iter().flat_map(|it| [prefix, it.nal]).collect::<Vec<_>>();
            return Ok(vec![Request {
                controls: shared(),
                data: data.concat(),
                is_continued: false,
            }]);
        }
        slices
            .iter()
            .enumerate()
            .map(|(at, slice)| {
                let mut controls = shared();
                controls.push(control(H264_SLICE_PARAMS, &slice.parameters(&dpb)?));
                controls.extend(
                    slice
                        .header
                        .weights
                        .iter()
                        .map(|it| control(H264_PRED_WEIGHTS, it)),
                );
                Ok(Request {
                    controls,
                    data: slice.nal.to_vec(),
                    is_continued: at + 1 < slices.len(),
                })
            })
            .collect()
    }
}

impl H264 {
    /// The scaling matrices, if the film's are not all flat.
    fn matrix(
        &self,
        picture: &PictureParametersH264,
        sent: &Sent,
    ) -> Result<Option<H264ScalingMatrix>, Fault> {
        let Some(matrix) = &sent.matrix else {
            return Ok(None);
        };
        let mut lists: MatrixH264 = read(matrix).ok_or(Fault::Broken("the scaling matrices"))?;
        // Without the 8x8 transform nothing uses the 8x8 lists, whatever they hold.
        if !bit(picture.pic_fields, 4) {
            lists.list_8x8 = [[16; 64]; 2];
        }
        let mut all = lists
            .list_4x4
            .as_flattened()
            .iter()
            .chain(lists.list_8x8.as_flattened());
        // A list's entry divides nothing into nothing: 1 to 255 (7.4.2.1.1.1).
        if all.any(|it| *it == 0) {
            return Err(Fault::Broken("a zero in a scaling matrix"));
        }
        // 16 everywhere is what a film without matrices has (7.4.2.1.1).
        let is_flat = lists.list_4x4.as_flattened().iter().all(|it| *it == 16)
            && lists.list_8x8.as_flattened().iter().all(|it| *it == 16);
        if is_flat {
            return Ok(None);
        }
        if !self.takes_matrix {
            return Err(Fault::NotOffered("scaling matrices"));
        }
        // Both keep rows. libva has the two 8x8 lists of luma; the other four are only for 4:4:4,
        // and are filled as a film without them would be (table 7-2, fall-back rule A).
        let [intra, inter] = lists.list_8x8;
        Ok(Some(H264ScalingMatrix {
            list_4x4: lists.list_4x4,
            list_8x8: [intra, inter, intra, inter, intra, inter],
        }))
    }
}

fn control<T: Writable>(id: u32, value: &T) -> Control {
    Control {
        id,
        value: bytes(value).to_vec(),
    }
}

/// Collects the kernel's flags.
fn flags<T: Copy + Default + std::ops::BitOr<Output = T>>(pairs: &[(bool, T)]) -> T {
    pairs
        .iter()
        .filter(|(is_set, _)| *is_set)
        .fold(T::default(), |all, (_, flag)| all | *flag)
}

fn profile_idc(profile: i32) -> u8 {
    match profile {
        PROFILE_H264_CONSTRAINED_BASELINE => 66,
        PROFILE_H264_MAIN => 77,
        PROFILE_H264_HIGH => 100,
        _ => 110,
    }
}

/// The smallest level that holds the size and the reference pictures (A.3.1 h, A.3.2 f); the
/// highest one if none does.
fn level(width: u32, height: u32, references: u8) -> u8 {
    let size = width * height;
    let kept = size.saturating_mul(references.max(1) as u32);
    LEVELS
        .iter()
        .find(|(_, most, most_kept)| {
            // Neither side is longer than the square root of eight pictures' worth.
            size <= *most && width * width <= 8 * most && height * height <= 8 * most && kept <= *most_kept
        })
        .map_or(62, |(level, _, _)| *level)
}

fn macroblocks(sps: &H264Sps) -> u32 {
    (sps.pic_width_in_mbs_minus1 as u32 + 1) * (sps.pic_height_in_map_units_minus1 as u32 + 1)
}

/// A sequence of the film's size and depth, 4:2:0, with no tool switched on.
fn plain_sequence(film: &Film) -> H264Sps {
    // The film's limits (`Film::check`) keep this within 16 bits and the level's table.
    let (width, height) = (film.width.div_ceil(16), film.height.div_ceil(16));
    H264Sps {
        profile_idc: profile_idc(film.profile),
        constraint_set_flags: constraints(film.profile),
        level_idc: level(width, height, 4),
        chroma_format_idc: 1,
        bit_depth_luma_minus8: film.depth - 8,
        bit_depth_chroma_minus8: film.depth - 8,
        max_num_ref_frames: 4,
        pic_width_in_mbs_minus1: width as u16 - 1,
        pic_height_in_map_units_minus1: height as u16 - 1,
        flags: H264_SPS_FRAME_MBS_ONLY | H264_SPS_DIRECT_8X8_INFERENCE,
        ..Default::default()
    }
}

/// Constrained Baseline is Baseline's number with constraint_set1_flag (A.2.1.1).
fn constraints(profile: i32) -> u8 {
    if profile == PROFILE_H264_CONSTRAINED_BASELINE {
        H264_SPS_CONSTRAINT_SET1
    } else {
        0
    }
}

fn sequence(picture: &PictureParametersH264, film: &Film) -> Result<H264Sps, Fault> {
    let field = |at: u32, count: u32| picture.seq_fields >> at & ((1u32 << count) - 1);
    let is_set = |at| bit(picture.seq_fields, at);
    let is_frames_only = is_set(4);
    // field_pic_flag, or one field named as the current picture.
    let parity = picture.current.flags & (PICTURE_H264_TOP_FIELD | PICTURE_H264_BOTTOM_FIELD);
    let is_field =
        bit(picture.pic_fields, 5) || parity == PICTURE_H264_TOP_FIELD || parity == PICTURE_H264_BOTTOM_FIELD;
    if (!is_frames_only || is_field) && !TAKES_INTERLACED {
        return Err(Fault::NotOffered("interlaced pictures"));
    }
    let width = picture.picture_width_in_mbs_minus1 as u32 + 1;
    let height = picture.picture_height_in_mbs_minus1 as u32 + 1;
    // Players round the film's size up to whole macroblocks, or do not.
    if width > film.width.div_ceil(16) || height > film.height.div_ceil(16) {
        return Err(Fault::Broken("a picture larger than the film"));
    }
    let has_high_tools = matches!(film.profile, PROFILE_H264_HIGH | PROFILE_H264_HIGH10);
    let chroma = field(0, 2) as u8;
    // Monochrome is part of the High profiles, and needs no other memory than 4:2:0.
    let is_taken = chroma == 1 || chroma == 0 && has_high_tools;
    // Bit 2: each colour as a picture of its own, which is 4:4:4 only.
    if !is_taken || is_set(2) {
        return Err(Fault::NotOffered("a colour format of this kind"));
    }
    // A monochrome film has no colour for a depth to be of.
    if picture.bit_depth_luma_minus8 != film.depth - 8
        || chroma != 0 && picture.bit_depth_chroma_minus8 != film.depth - 8
    {
        return Err(Fault::NotOffered("a depth other than the film's"));
    }
    let (frame_bits, order_type, order_bits) = (field(8, 4), field(12, 2), field(14, 4));
    // Only order count type 0 has a length of its least bits (7.3.2.1.1).
    let order_bits = if order_type == 0 { order_bits } else { 0 };
    if frame_bits > 12 || order_type > 2 || order_bits > 12 || picture.num_ref_frames > 16 {
        return Err(Fault::Broken("the sequence's numbers"));
    }
    Ok(H264Sps {
        profile_idc: profile_idc(film.profile),
        constraint_set_flags: constraints(film.profile),
        level_idc: level(width, height, picture.num_ref_frames),
        chroma_format_idc: chroma,
        bit_depth_luma_minus8: picture.bit_depth_luma_minus8,
        bit_depth_chroma_minus8: picture.bit_depth_luma_minus8,
        log2_max_frame_num_minus4: frame_bits as u8,
        pic_order_cnt_type: order_type as u8,
        log2_max_pic_order_cnt_lsb_minus4: order_bits as u8,
        max_num_ref_frames: picture.num_ref_frames,
        // The offsets of order type 1 are not sent: the order counts come already worked out.
        pic_width_in_mbs_minus1: picture.picture_width_in_mbs_minus1,
        // Whole frames: a map unit is a macroblock (7.4.2.1.1).
        pic_height_in_map_units_minus1: picture.picture_height_in_mbs_minus1,
        flags: flags(&[
            (
                order_type == 1 && is_set(18),
                H264_SPS_DELTA_PIC_ORDER_ALWAYS_ZERO,
            ),
            (is_set(3), H264_SPS_GAPS_IN_FRAME_NUM_ALLOWED),
            (is_frames_only, H264_SPS_FRAME_MBS_ONLY),
            (!is_frames_only && is_set(5), H264_SPS_MB_ADAPTIVE_FRAME_FIELD),
            (is_set(6), H264_SPS_DIRECT_8X8_INFERENCE),
        ]),
        ..Default::default()
    })
}

fn picture_set(
    picture: &PictureParametersH264,
    slices: &[SentSlice],
    has_matrix: bool,
) -> Result<H264Pps, Fault> {
    // No profile that is taken has slice groups (A.2): a slice's header would end elsewhere.
    if picture.num_slice_groups_minus1 != 0 {
        return Err(Fault::NotOffered("slice groups"));
    }
    // The player adds QpBdOffset to the two starting quantizers (seen with FFmpeg, README.md); the
    // decoder takes the stream's own numbers, in their ranges (7.4.2.2).
    let depth_offset = 6 * picture.bit_depth_luma_minus8.min(6) as i16;
    let qp = picture.pic_init_qp_minus26 as i16 - depth_offset;
    let qs = picture.pic_init_qs_minus26 as i16 - depth_offset;
    let is_sane = picture.pic_fields >> 2 & 3 != 3
        && (-26 - depth_offset..=25).contains(&qp)
        && (-26..=25).contains(&qs)
        && (-12..=12).contains(&picture.chroma_qp_index_offset)
        && (-12..=12).contains(&picture.second_chroma_qp_index_offset)
        // SliceQPY (7.4.3).
        && slices
            .iter()
            .all(|it| (-depth_offset..=51).contains(&(26 + qp + it.header.qp_delta as i16)));
    if !is_sane {
        return Err(Fault::Broken("the picture set's numbers"));
    }
    let is_set = |at| bit(picture.pic_fields, at);
    // libva has no default list lengths. A slice that does not say its own was given the default
    // by the player; if every slice says its own, the default is never used.
    let default = |list: usize, kinds: &[u32]| {
        slices
            .iter()
            .find(|it| !it.header.is_override && kinds.contains(&it.header.kind))
            .map_or(0, |it| it.header.last_entry[list])
    };
    Ok(H264Pps {
        // The sequence's number is not sent, and both go to the kernel together.
        pic_parameter_set_id: slices.first().map_or(0, |it| it.header.picture_set),
        num_ref_idx_l0_default_active_minus1: default(0, &[SLICE_P, SLICE_B]),
        num_ref_idx_l1_default_active_minus1: default(1, &[SLICE_B]),
        weighted_bipred_idc: (picture.pic_fields >> 2 & 3) as u8,
        pic_init_qp_minus26: qp as i8,
        pic_init_qs_minus26: qs as i8,
        chroma_qp_index_offset: picture.chroma_qp_index_offset,
        second_chroma_qp_index_offset: picture.second_chroma_qp_index_offset,
        flags: flags(&[
            (is_set(0), H264_PPS_ENTROPY_CODING_MODE),
            (is_set(7), H264_PPS_BOTTOM_FIELD_PIC_ORDER_IN_FRAME),
            (is_set(1), H264_PPS_WEIGHTED_PRED),
            (is_set(8), H264_PPS_DEBLOCKING_FILTER_CONTROL_PRESENT),
            (is_set(6), H264_PPS_CONSTRAINED_INTRA_PRED),
            (is_set(9), H264_PPS_REDUNDANT_PIC_CNT_PRESENT),
            (is_set(4), H264_PPS_TRANSFORM_8X8_MODE),
            (has_matrix, H264_PPS_SCALING_MATRIX_PRESENT),
        ]),
        ..Default::default()
    })
}

/// The pictures that this one, or a later one, refers to.
struct Dpb {
    entries: Vec<H264DpbEntry>,
    /// The surface of each entry.
    surfaces: Vec<u32>,
    has_stand_in: bool,
}

impl Dpb {
    fn new(
        picture: &PictureParametersH264,
        references: &References,
        frame_num: u16,
        sps: &H264Sps,
        is_intra: bool,
    ) -> Result<Dpb, Fault> {
        let listed = || {
            picture.references.iter().filter(|it| {
                let is_kept =
                    it.flags & (PICTURE_H264_SHORT_TERM_REFERENCE | PICTURE_H264_LONG_TERM_REFERENCE);
                it.surface != INVALID_SURFACE && it.flags & PICTURE_H264_INVALID == 0 && is_kept != 0
            })
        };
        // Every picture the player lists is asked for, or it may lose its place in the decoder.
        for it in picture
            .references
            .iter()
            .filter(|it| it.flags & PICTURE_H264_INVALID == 0)
        {
            references.timestamp(it.surface);
        }
        let decoded: Vec<(i32, u64)> = listed()
            .filter_map(|it| Some((it.top_order_count, references.timestamp(it.surface)?)))
            .collect();
        let most_frame_num = 1i64 << (sps.log2_max_frame_num_minus4 + 4);
        let mut dpb = Dpb {
            entries: Vec::new(),
            surfaces: Vec::new(),
            has_stand_in: false,
        };
        for it in listed() {
            let is_long_term = it.flags & PICTURE_H264_LONG_TERM_REFERENCE != 0;
            if is_long_term && it.flags & PICTURE_H264_SHORT_TERM_REFERENCE != 0 {
                return Err(Fault::Broken("a reference marked twice"));
            }
            let parity = it.flags & (PICTURE_H264_TOP_FIELD | PICTURE_H264_BOTTOM_FIELD);
            if parity == PICTURE_H264_TOP_FIELD || parity == PICTURE_H264_BOTTOM_FIELD {
                return Err(Fault::NotOffered("references to single fields"));
            }
            let timestamp = match references.timestamp(it.surface) {
                Some(timestamp) => timestamp,
                // A picture of I slices uses none of them.
                None if is_intra => continue,
                // The picture nearest in time stands in: a wrong patch rather than no picture.
                // It keeps the place in the lists that the decoder may build itself.
                None => {
                    dpb.has_stand_in = true;
                    decoded
                        .iter()
                        .min_by_key(|(order, _)| order.abs_diff(it.top_order_count))
                        .map(|(_, timestamp)| *timestamp)
                        .ok_or(Fault::Reference)?
                }
            };
            // FrameNum is below MaxFrameNum, LongTermFrameIdx below 16 (7.4.3, 7.4.3.3).
            let most = if is_long_term { 16 } else { most_frame_num };
            let number = u16::try_from(it.frame_idx)
                .ok()
                .filter(|it| (*it as i64) < most)
                .ok_or(Fault::Broken("a frame's number"))?;
            // PicNum of a frame, or LongTermPicNum (8.2.4.1): a short-term number above the
            // current one is from before the numbers started again.
            let pic_num = if !is_long_term && number > frame_num {
                number as i64 - most_frame_num
            } else {
                number as i64
            };
            dpb.surfaces.push(it.surface);
            dpb.entries.push(H264DpbEntry {
                reference_ts: timestamp,
                // The kernel's field has no sign; the decoder reads it with one.
                pic_num: pic_num as u32,
                frame_num: number,
                fields: H264_FRAME_REF,
                top_field_order_cnt: it.top_order_count,
                bottom_field_order_cnt: it.bottom_order_count,
                flags: flags(&[
                    (true, H264_DPB_VALID),
                    (true, H264_DPB_ACTIVE),
                    (is_long_term, H264_DPB_LONG_TERM),
                ]),
                ..Default::default()
            });
        }
        Ok(dpb)
    }

    /// A slice's list as places in the entries. A place without a picture is left empty: a film
    /// may name more places than it has pictures, and then never uses them.
    fn list(&self, from: &[PictureH264; 32], last: Option<u8>) -> Result<[H264Reference; 32], Fault> {
        let mut out: [H264Reference; 32] = [zeroed(); 32];
        let Some(last) = last else {
            return Ok(out);
        };
        for (to, from) in out.iter_mut().zip(from).take(last as usize + 1) {
            if from.surface == INVALID_SURFACE || from.flags & PICTURE_H264_INVALID != 0 {
                continue;
            }
            // Two entries share a surface where numbers were skipped; the number tells them apart.
            let is_surface = |at: &usize| self.surfaces[*at] == from.surface;
            let places = || (0..self.surfaces.len()).filter(is_surface);
            // Where no number matches, the surface alone says which only if it has one entry.
            let alone = || places().next().filter(|_| places().count() == 1);
            let place = places()
                .find(|at| self.entries[*at].frame_num as u32 == from.frame_idx)
                .or_else(alone)
                .ok_or(Fault::Broken("a slice's lists"))?;
            *to = H264Reference {
                fields: H264_FRAME_REF,
                index: place as u8,
            };
        }
        Ok(out)
    }
}

fn decode_params(picture: &PictureParametersH264, dpb: &Dpb, slices: &[SentSlice]) -> H264DecodeParams {
    // These are the same in every slice of a picture (7.4.3).
    let header = &slices[0].header;
    let has = |kinds: &[u32]| slices.iter().any(|it| kinds.contains(&it.header.kind));
    let mut entries: [H264DpbEntry; 16] = [zeroed(); 16];
    for (to, from) in entries.iter_mut().zip(&dpb.entries) {
        *to = *from;
    }
    H264DecodeParams {
        dpb: entries,
        nal_ref_idc: header.nal_ref_idc as u16,
        frame_num: header.frame_num,
        top_field_order_cnt: picture.current.top_order_count,
        bottom_field_order_cnt: picture.current.bottom_order_count,
        idr_pic_id: header.idr_pic_id,
        pic_order_cnt_lsb: header.order_lsb,
        delta_pic_order_cnt_bottom: header.delta_bottom,
        delta_pic_order_cnt0: header.delta[0],
        delta_pic_order_cnt1: header.delta[1],
        dec_ref_pic_marking_bit_size: header.marking_bits,
        pic_order_cnt_bit_size: header.order_bits,
        flags: flags(&[
            (header.is_idr, H264_DECODE_IDR_PIC),
            (header.is_field, H264_DECODE_FIELD_PIC),
            (header.is_bottom, H264_DECODE_BOTTOM_FIELD),
            // What the picture is by the slices in it.
            (has(&[SLICE_B]), H264_DECODE_BFRAME),
            (has(&[SLICE_P]) && !has(&[SLICE_B]), H264_DECODE_PFRAME),
        ]),
        ..Default::default()
    }
}

struct SentSlice<'a> {
    sent: Box<SliceParametersH264>,
    /// The slice's unit (7.3.1), its header byte first.
    nal: &'a [u8],
    header: Header,
}

impl<'a> SentSlice<'a> {
    fn new(slice: &'a Slice, picture: &PictureParametersH264, sps: &H264Sps) -> Result<Self, Fault> {
        let sent: SliceParametersH264 =
            read(&slice.parameters).ok_or(Fault::Broken("a slice's parameters"))?;
        if sent.slice_data_flag != SLICE_DATA_FLAG_ALL {
            return Err(Fault::NotOffered("slices in several pieces"));
        }
        let from = sent.slice_data_offset as usize;
        let nal = from
            .checked_add(sent.slice_data_size as usize)
            .and_then(|to| slice.data.get(from..to))
            .ok_or(Fault::Broken("a slice outside its data"))?;
        // Players may leave the zeros that a film puts before the next start code; a unit never
        // ends with one (7.4.1). A cabac_zero_word stays: the 3 added after it ends the unit.
        let nal = &nal[..nal.iter().rposition(|it| *it != 0).map_or(0, |last| last + 1)];
        let defaults = [
            sent.num_ref_idx_l0_active_minus1,
            sent.num_ref_idx_l1_active_minus1,
        ];
        let header = Header::read(nal, picture, sps, defaults)?;
        Ok(SentSlice {
            sent: Box::new(sent),
            nal,
            header,
        })
    }

    fn parameters(&self, dpb: &Dpb) -> Result<H264SliceParams, Fault> {
        let header = &self.header;
        let kind = header.kind;
        let has_first = matches!(kind, SLICE_P | SLICE_B);
        let has_second = kind == SLICE_B;
        let last = |list: usize, is_used: bool| is_used.then_some(header.last_entry[list]);
        Ok(H264SliceParams {
            header_bit_size: header.bit_size,
            first_mb_in_slice: header.first_macroblock,
            slice_type: kind as u8,
            redundant_pic_cnt: header.redundant_count,
            cabac_init_idc: header.cabac_init_idc,
            slice_qp_delta: header.qp_delta,
            disable_deblocking_filter_idc: header.deblocking_idc,
            slice_alpha_c0_offset_div2: header.alpha_offset,
            slice_beta_offset_div2: header.beta_offset,
            num_ref_idx_l0_active_minus1: last(0, has_first).unwrap_or(0),
            num_ref_idx_l1_active_minus1: last(1, has_second).unwrap_or(0),
            ref_pic_list0: dpb.list(&self.sent.list_0, last(0, has_first))?,
            ref_pic_list1: dpb.list(&self.sent.list_1, last(1, has_second))?,
            flags: flags(&[(header.is_spatial, H264_SLICE_DIRECT_SPATIAL_MV_PRED)]),
            ..Default::default()
        })
    }
}

/// What the slice's header says (7.3.3). Sizes in bits are counted without the bytes added
/// against start codes: those are not part of any syntax element (7.4.1), and whoever reads the
/// header, the decoder too, takes them out first. libva's slice_data_bit_offset counts the same
/// way.
#[derive(Default)]
struct Header {
    nal_ref_idc: u8,
    is_idr: bool,
    first_macroblock: u32,
    kind: u32,
    picture_set: u8,
    frame_num: u16,
    is_field: bool,
    is_bottom: bool,
    idr_pic_id: u16,
    order_lsb: u16,
    delta_bottom: i32,
    delta: [i32; 2],
    /// Bits of the order count's elements, and of dec_ref_pic_marking().
    order_bits: u32,
    marking_bits: u32,
    redundant_count: u8,
    is_spatial: bool,
    is_override: bool,
    /// num_ref_idx_l0_active_minus1 and l1: the slice's own, or else what the player gave.
    last_entry: [u8; 2],
    weights: Option<H264PredWeights>,
    cabac_init_idc: u8,
    qp_delta: i8,
    deblocking_idc: u8,
    alpha_offset: i8,
    beta_offset: i8,
    /// Bits from the unit's first byte to slice_data().
    bit_size: u32,
}

impl Header {
    /// What all slices of a picture have in common.
    fn of_picture(&self) -> impl PartialEq {
        (
            (self.picture_set, self.frame_num, self.is_field, self.is_bottom),
            (self.is_idr, self.idr_pic_id, self.nal_ref_idc != 0),
            (self.order_lsb, self.delta_bottom, self.delta),
            (self.order_bits, self.marking_bits),
        )
    }
}

/// ue(v) with the most the standard allows.
fn number_up_to(bits: &mut Bits, most: u32) -> Result<u32, Fault> {
    let value = bits.exp_golomb()?;
    (value <= most)
        .then_some(value)
        .ok_or(Fault::Broken("a number in a slice's header"))
}

/// se(v) within the standard's range.
fn signed_between<T: TryFrom<i32>>(
    bits: &mut Bits,
    range: std::ops::RangeInclusive<i32>,
) -> Result<T, Fault> {
    let value = bits.signed_exp_golomb()?;
    Some(value)
        .filter(|it| range.contains(it))
        .and_then(|it| T::try_from(it).ok())
        .ok_or(Fault::Broken("a number in a slice's header"))
}

impl Header {
    fn read(
        nal: &[u8],
        picture: &PictureParametersH264,
        sps: &H264Sps,
        defaults: [u8; 2],
    ) -> Result<Header, Fault> {
        let is_set = |at| bit(picture.pic_fields, at);
        let mut bits = Bits::new(nal);
        let mut header = Header::default();
        bits.skip(1)?;
        header.nal_ref_idc = bits.number(2)? as u8;
        let unit_type = bits.number(5)? as u8;
        if !matches!(unit_type, NAL_SLICE | NAL_IDR_SLICE) {
            return Err(Fault::NotOffered("data other than plain slices"));
        }
        header.is_idr = unit_type == NAL_IDR_SLICE;
        header.first_macroblock = number_up_to(&mut bits, macroblocks(sps) - 1)?;
        header.kind = number_up_to(&mut bits, 9)? % 5;
        // Only the Extended profile has them (A.2).
        if matches!(header.kind, SLICE_SP | SLICE_SI) {
            return Err(Fault::NotOffered("switching slices"));
        }
        header.picture_set = number_up_to(&mut bits, 255)? as u8;
        header.frame_num = bits.number(sps.log2_max_frame_num_minus4 as u32 + 4)? as u16;
        if sps.flags & H264_SPS_FRAME_MBS_ONLY == 0 {
            header.is_field = bits.flag()?;
            if header.is_field {
                header.is_bottom = bits.flag()?;
            }
        }
        if header.is_idr {
            header.idr_pic_id = number_up_to(&mut bits, 65_535)? as u16;
        }
        let has_bottom = is_set(7) && !header.is_field;
        let from = bits.position();
        if sps.pic_order_cnt_type == 0 {
            header.order_lsb = bits.number(sps.log2_max_pic_order_cnt_lsb_minus4 as u32 + 4)? as u16;
            if has_bottom {
                header.delta_bottom = bits.signed_exp_golomb()?;
            }
        }
        if sps.pic_order_cnt_type == 1 && sps.flags & H264_SPS_DELTA_PIC_ORDER_ALWAYS_ZERO == 0 {
            header.delta[0] = bits.signed_exp_golomb()?;
            if has_bottom {
                header.delta[1] = bits.signed_exp_golomb()?;
            }
        }
        header.order_bits = (bits.position() - from) as u32;
        if is_set(9) {
            header.redundant_count = number_up_to(&mut bits, 127)? as u8;
        }
        if header.kind == SLICE_B {
            header.is_spatial = bits.flag()?;
        }
        header.last_entry = defaults;
        let is_predicted = matches!(header.kind, SLICE_P | SLICE_B);
        let lists = if header.kind == SLICE_B {
            2
        } else {
            is_predicted as usize
        };
        // A field names each frame twice.
        let most = if header.is_field { 31 } else { 15 };
        if is_predicted {
            header.is_override = bits.flag()?;
            if header.is_override {
                for last in &mut header.last_entry[..lists] {
                    *last = number_up_to(&mut bits, most)? as u8;
                }
            }
            if header.last_entry[..lists].iter().any(|it| *it as u32 > most) {
                return Err(Fault::Broken("the length of a slice's lists"));
            }
        }
        // ref_pic_list_modification(): the player's lists already have it applied.
        for _ in 0..lists {
            if bits.flag()? {
                changes(&mut bits, 3, |bits, command| {
                    if command > 3 {
                        return Err(Fault::Broken("the changes to a list"));
                    }
                    bits.exp_golomb()?;
                    Ok(())
                })?;
            }
        }
        let is_weighted = (is_set(1) && header.kind == SLICE_P)
            || (picture.pic_fields >> 2 & 3 == 1 && header.kind == SLICE_B);
        if is_weighted {
            header.weights = Some(weights(&mut bits, sps, &header.last_entry[..lists])?);
        }
        if header.nal_ref_idc != 0 {
            let from = bits.position();
            marking(&mut bits, header.is_idr)?;
            header.marking_bits = (bits.position() - from) as u32;
        }
        if is_set(0) && header.kind != SLICE_I {
            header.cabac_init_idc = number_up_to(&mut bits, 2)? as u8;
        }
        // Down to -26 - QpBdOffset (7.4.3).
        header.qp_delta = signed_between(&mut bits, -87..=77)?;
        if is_set(8) {
            header.deblocking_idc = number_up_to(&mut bits, 2)? as u8;
            if header.deblocking_idc != 1 {
                header.alpha_offset = signed_between(&mut bits, -6..=6)?;
                header.beta_offset = signed_between(&mut bits, -6..=6)?;
            }
        }
        // Slice groups would add a number here; no profile that is taken has them.
        header.bit_size = u32::try_from(bits.position()).map_err(|_| Fault::Broken("a slice's header"))?;
        // A slice has data after its header.
        bits.flag()?;
        Ok(header)
    }
}

/// A list of commands that ends with `end`: the changes to a list (7.3.3.1) and the marking of
/// references (7.3.3.3). `rest` reads what belongs to one command.
fn changes(
    bits: &mut Bits,
    end: u32,
    rest: impl Fn(&mut Bits, u32) -> Result<(), Fault>,
) -> Result<(), Fault> {
    // More than any list or marking can use: a longer run is a broken film.
    for _ in 0..=96 {
        let command = bits.exp_golomb()?;
        if command == end {
            return Ok(());
        }
        rest(bits, command)?;
    }
    Err(Fault::Broken("a slice's header that does not end"))
}

/// dec_ref_pic_marking() (7.3.3.3): read for its size.
fn marking(bits: &mut Bits, is_idr: bool) -> Result<(), Fault> {
    if is_idr {
        bits.skip(2)?;
    } else if bits.flag()? {
        changes(bits, 0, |bits, command| {
            if command > 6 {
                return Err(Fault::Broken("the marking of references"));
            }
            // 1 and 3 name a picture, 3 and 6 a long-term number, 2 and 4 one number.
            for _ in 0..[0, 1, 1, 2, 1, 0, 1][command as usize] {
                bits.exp_golomb()?;
            }
            Ok(())
        })?;
    }
    Ok(())
}

/// pred_weight_table() (7.3.3.2). Where a weight is not written it is inferred (7.4.3.2).
fn weights(bits: &mut Bits, sps: &H264Sps, lists: &[u8]) -> Result<H264PredWeights, Fault> {
    let has_chroma = sps.chroma_format_idc != 0;
    let luma = number_up_to(bits, 7)?;
    let chroma = if has_chroma { number_up_to(bits, 7)? } else { 0 };
    let mut table: H264PredWeights = zeroed();
    table.luma_log2_weight_denom = luma as u16;
    table.chroma_log2_weight_denom = chroma as u16;
    // Weights and offsets alike (7.4.3.2).
    let value = |bits: &mut Bits| signed_between::<i16>(bits, -128..=127);
    for (factors, last) in table.weight_factors.iter_mut().zip(lists) {
        for at in 0..=*last as usize {
            let (weight, offset) = (&mut factors.luma_weight[at], &mut factors.luma_offset[at]);
            *weight = 1 << luma;
            if bits.flag()? {
                *weight = value(bits)?;
                *offset = value(bits)?;
            }
            if has_chroma {
                factors.chroma_weight[at] = [1 << chroma; 2];
                if bits.flag()? {
                    for side in 0..2 {
                        factors.chroma_weight[at][side] = value(bits)?;
                        factors.chroma_offset[at][side] = value(bits)?;
                    }
                }
            }
        }
    }
    Ok(table)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::formats::Ability;
    use crate::recording::{decoder, Writer};
    use crate::sent;

    mod start {
        include!(concat!(env!("CARGO_MANIFEST_DIR"), "/fuzz/start/h264.rs"));
    }
    use start::{put_picture, unit};

    const ENTROPY: u32 = 1;
    const WEIGHTED: u32 = 1 << 1;
    const BOTTOM_ORDER: u32 = 1 << 7;
    const DEBLOCKING: u32 = 1 << 8;
    const SHORT: u32 = PICTURE_H264_SHORT_TERM_REFERENCE;
    const LONG: u32 = PICTURE_H264_LONG_TERM_REFERENCE;

    /// VAPictureParameterBufferH264 of a 1920 x 1088 picture, frame number 2, four references.
    fn picture_bytes(pic_fields: u32) -> Vec<u8> {
        let mut out = sent!(PictureParametersH264 {
            picture_width_in_mbs_minus1: 119,
            picture_height_in_mbs_minus1: 67,
            num_ref_frames: 4,
            seq_fields: start::SEQUENCE,
            pic_init_qp_minus26: -3,
            chroma_qp_index_offset: 2,
            pic_fields: pic_fields,
            frame_num: 2,
        });
        put_picture(&mut out, 0, 9, 2, 0, 65_540);
        for at in 0..16 {
            put_picture(
                &mut out,
                36 + 36 * at,
                INVALID_SURFACE,
                0,
                PICTURE_H264_INVALID,
                0,
            );
        }
        out
    }

    /// A list of VASliceParameterBufferH264 at `at`: places without a picture, then these.
    fn slice_bytes(size: usize, defaults: [u8; 2], lists: [&[(u32, u32)]; 2]) -> Vec<u8> {
        let mut out = sent!(SliceParametersH264 {
            slice_data_size: size as u32,
            num_ref_idx_l0_active_minus1: defaults[0],
            num_ref_idx_l1_active_minus1: defaults[1],
        });
        for (from, list) in [28, 1180].into_iter().zip(lists) {
            for at in 0..32 {
                let (surface, number) = list.get(at).copied().unwrap_or((INVALID_SURFACE, 0));
                put_picture(&mut out, from + 36 * at, surface, number, 0, 0);
            }
        }
        out
    }

    fn all_controls() -> Abilities {
        let mut abilities = decoder(
            &[
                H264_DECODE_MODE,
                H264_START_CODE,
                H264_SPS,
                H264_PPS,
                H264_SCALING_MATRIX,
                H264_PRED_WEIGHTS,
                H264_SLICE_PARAMS,
                H264_DECODE_PARAMS,
            ],
            1,
        );
        abilities.controls.insert(
            H264_PROFILE,
            Ability {
                choices: vec![
                    H264_PROFILE_CONSTRAINED_BASELINE,
                    H264_PROFILE_MAIN,
                    H264_PROFILE_HIGH,
                    H264_PROFILE_HIGH_10,
                ],
                ..Default::default()
            },
        );
        abilities
    }

    fn film(profile: i32) -> Film {
        Film {
            profile,
            width: 1920,
            height: 1080,
            depth: 8,
        }
    }

    /// Only one way to hand over the slices.
    fn by(mode: i64) -> Abilities {
        let mut abilities = all_controls();
        abilities.controls.get_mut(&H264_DECODE_MODE).unwrap().choices = vec![mode];
        abilities
    }

    fn value<T: crate::border::plain::Readable>(request: &Request, id: u32) -> T {
        let control = request.controls.iter().find(|it| it.id == id).unwrap();
        assert_eq!(control.value.len(), std::mem::size_of::<T>());
        read(&control.value).unwrap()
    }

    /// An IDR slice of I macroblocks, the first of its picture, up to slice_data().
    fn idr_slice(order_lsb: u32) -> Writer {
        // The unit's header; first macroblock 0, I, parameter set 3, frame number 0.
        let slice = Writer::default()
            .bits(0x65, 8)
            .golomb(0)
            .golomb(7)
            .golomb(3)
            .bits(0, 8);
        // idr_pic_id 1, the order count, and the two flags of the marking.
        let slice = slice.golomb(1).bits(order_lsb, 8).bits(0, 2);
        slice.signed(4)
    }

    #[test]
    fn an_idr_slice_fills_what_libva_leaves_out() {
        let mut format = H264::default();
        format
            .start(&by(DECODE_MODE_SLICE_BASED), &film(PROFILE_H264_MAIN))
            .unwrap();
        let nal = unit(idr_slice(6));
        let sent = Sent {
            picture: picture_bytes(0),
            matrix: None,
            slices: vec![Slice {
                parameters: slice_bytes(nal.len(), [0, 0], [&[], &[]]),
                data: nal.clone().into(),
            }],
        };
        let requests = format.picture(&sent, &References::default()).unwrap();
        let [request] = &requests[..] else {
            panic!("one request")
        };
        assert_eq!((&request.data, request.is_continued), (&nal, false));
        let decode: H264DecodeParams = value(request, H264_DECODE_PARAMS);
        assert_eq!(
            (decode.idr_pic_id, decode.pic_order_cnt_lsb, decode.nal_ref_idc),
            (1, 6, 3)
        );
        assert_eq!(
            (decode.pic_order_cnt_bit_size, decode.dec_ref_pic_marking_bit_size),
            (8, 2)
        );
        assert_eq!(
            (decode.top_field_order_cnt, decode.flags),
            (65_540, H264_DECODE_IDR_PIC)
        );
        let sps: H264Sps = value(request, H264_SPS);
        // 8160 macroblocks and four kept pictures: level 4.
        assert_eq!(
            (sps.profile_idc, sps.level_idc, sps.chroma_format_idc),
            (77, 40, 1)
        );
        assert_eq!(
            (sps.pic_width_in_mbs_minus1, sps.pic_height_in_map_units_minus1),
            (119, 67)
        );
        assert_eq!(
            (
                sps.log2_max_frame_num_minus4,
                sps.log2_max_pic_order_cnt_lsb_minus4
            ),
            (4, 4)
        );
        assert_eq!(sps.flags, H264_SPS_FRAME_MBS_ONLY | H264_SPS_DIRECT_8X8_INFERENCE);
        let pps: H264Pps = value(request, H264_PPS);
        assert_eq!(
            (
                pps.pic_parameter_set_id,
                pps.pic_init_qp_minus26,
                pps.chroma_qp_index_offset
            ),
            (3, -3, 2)
        );
        let slice: H264SliceParams = value(request, H264_SLICE_PARAMS);
        // Byte 1, then 1 + 7 + 5 + 8 + 3 + 8 + 2 + 7 bits.
        assert_eq!(
            (slice.header_bit_size, slice.slice_type, slice.slice_qp_delta),
            (49, 2, 4)
        );
    }

    /// Marking: forget a short-term picture, make this one long-term, end.
    fn marked(slice: Writer) -> Writer {
        slice.bits(1, 1).golomb(1).golomb(0).golomb(6).golomb(1).golomb(0)
    }

    /// A P slice with everything a header may have, up to slice_data().
    fn p_slice(first_macroblock: u32) -> Writer {
        // nal_ref_idc 2; P, parameter set 0, frame number 2.
        let slice = Writer::default()
            .bits(0x41, 8)
            .golomb(first_macroblock)
            .golomb(0)
            .golomb(0)
            .bits(2, 8);
        // Order count 12, the bottom field's -2 after it.
        let slice = slice.bits(12, 8).signed(-2);
        // Its own list length, three entries; the list changed, two commands.
        let slice = slice
            .bits(1, 1)
            .golomb(2)
            .bits(1, 1)
            .golomb(0)
            .golomb(1)
            .golomb(2)
            .golomb(0)
            .golomb(3);
        // Weights: denominators 5 and 4; luma for the first entry, chroma for the third.
        let slice = slice.golomb(5).golomb(4);
        let slice = slice.bits(1, 1).signed(40).signed(-7).bits(0, 1);
        let slice = slice.bits(0, 1).bits(0, 1);
        let slice = slice
            .bits(0, 1)
            .bits(1, 1)
            .signed(1)
            .signed(2)
            .signed(3)
            .signed(-4);
        let slice = marked(slice);
        // cabac_init_idc 1, slice_qp_delta -5, filter on with offsets 2 and -3.
        slice.golomb(1).signed(-5).golomb(0).signed(2).signed(-3)
    }

    const ALL: u32 = ENTROPY | WEIGHTED | BOTTOM_ORDER | DEBLOCKING;

    /// Frame numbers have 8 bits and this picture's is 2: 250 is from before they started
    /// again, 1 is the one before, and one picture is long-term.
    fn references_bytes(picture: &mut [u8]) {
        put_picture(picture, 36, 7, 250, SHORT, 65_530);
        put_picture(picture, 36 + 36, 5, 1, SHORT, 65_538);
        put_picture(picture, 36 + 72, 4, 0, LONG, 65_500);
    }

    fn p_picture(slices: &[Vec<u8>]) -> Sent {
        let mut picture = picture_bytes(ALL);
        references_bytes(&mut picture);
        Sent {
            picture,
            matrix: None,
            slices: slices
                .iter()
                .map(|nal| Slice {
                    // The second place has no picture.
                    parameters: slice_bytes(
                        nal.len(),
                        [0, 0],
                        [&[(5, 1), (INVALID_SURFACE, 0), (4, 0)], &[]],
                    ),
                    data: nal.clone().into(),
                })
                .collect(),
        }
    }

    const DECODED: [(u32, u64); 3] = [(7, 100), (5, 200), (4, 300)];

    #[test]
    fn a_predicted_picture_slice_by_slice() {
        let mut format = H264::default();
        format
            .start(&by(DECODE_MODE_SLICE_BASED), &film(PROFILE_H264_HIGH))
            .unwrap();
        let nals = [unit(p_slice(0)), unit(p_slice(4000))];
        let requests = format
            .picture(&p_picture(&nals), &References::new(DECODED))
            .unwrap();
        assert_eq!(requests.len(), 2);
        assert_eq!(
            requests.iter().map(|it| it.is_continued).collect::<Vec<_>>(),
            [true, false]
        );
        assert_eq!(requests[1].data, nals[1]);

        let decode: H264DecodeParams = value(&requests[0], H264_DECODE_PARAMS);
        let entries = decode.dpb.iter().take(3);
        let numbers: Vec<_> = entries
            .map(|it| (it.reference_ts, it.pic_num as i32, it.frame_num, it.flags))
            .collect();
        let short = H264_DPB_VALID | H264_DPB_ACTIVE;
        assert_eq!(
            numbers,
            [
                (100, -6, 250, short),
                (200, 1, 1, short),
                (300, 0, 0, short | H264_DPB_LONG_TERM)
            ]
        );
        assert_eq!(decode.dpb[3].flags, 0);
        assert_eq!(
            (decode.delta_pic_order_cnt_bottom, decode.pic_order_cnt_bit_size),
            (-2, 8 + 5)
        );
        // 1 flag, then ue(1), ue(0), ue(6), ue(1), ue(0).
        assert_eq!(decode.dec_ref_pic_marking_bit_size, 1 + 3 + 1 + 5 + 3 + 1);
        assert_eq!(decode.flags, H264_DECODE_PFRAME);

        let slice: H264SliceParams = value(&requests[1], H264_SLICE_PARAMS);
        assert_eq!((slice.first_mb_in_slice, slice.slice_type), (4000, 0));
        assert_eq!(
            (
                slice.num_ref_idx_l0_active_minus1,
                slice.cabac_init_idc,
                slice.slice_qp_delta
            ),
            (2, 1, -5)
        );
        assert_eq!(
            (slice.slice_alpha_c0_offset_div2, slice.slice_beta_offset_div2),
            (2, -3)
        );
        let list: Vec<_> = slice
            .ref_pic_list0
            .iter()
            .take(4)
            .map(|it| (it.fields, it.index))
            .collect();
        assert_eq!(list, [(3, 1), (0, 0), (3, 2), (0, 0)]);
        let weights: H264PredWeights = value(&requests[0], H264_PRED_WEIGHTS);
        assert_eq!(
            (weights.luma_log2_weight_denom, weights.chroma_log2_weight_denom),
            (5, 4)
        );
        let [first, _] = &weights.weight_factors;
        assert_eq!(first.luma_weight[..4], [40, 32, 32, 0]);
        assert_eq!(first.luma_offset[..2], [-7, 0]);
        assert_eq!(first.chroma_weight[..3], [[16, 16], [16, 16], [1, 3]]);
        assert_eq!(first.chroma_offset[2], [2, -4]);
    }

    #[test]
    fn whole_pictures_get_start_codes_and_the_default_lengths() {
        let mut format = H264::default();
        let opening = format.start(&all_controls(), &film(PROFILE_H264_HIGH)).unwrap();
        assert_eq!(
            opening.ways[0].value,
            (DECODE_MODE_FRAME_BASED as i32).to_le_bytes()
        );
        assert_eq!(opening.ways[1].value, (START_CODE_ANNEX_B as i32).to_le_bytes());
        // A slice that says its own length, and one that uses the default of 2 the player gave.
        let own = unit(p_slice(0));
        let other = Writer::default()
            .bits(0x41, 8)
            .golomb(9)
            .golomb(0)
            .golomb(0)
            .bits(2, 8);
        let other = other.bits(12, 8).signed(-2).bits(0, 1).bits(0, 1);
        let other = marked(other.golomb(0).golomb(0).bits(0, 4));
        let other = unit(other.golomb(0).signed(0).golomb(1).bits(0x55, 8));
        let mut sent = p_picture(&[own.clone(), other.clone()]);
        sent.slices[1].parameters[18] = 1;
        let requests = format.picture(&sent, &References::new(DECODED)).unwrap();
        let [request] = &requests[..] else {
            panic!("one request")
        };
        let data = [&START_CODE[..], &own, &START_CODE, &other].concat();
        assert_eq!(request.data, data);
        let pps: H264Pps = value(request, H264_PPS);
        assert_eq!(pps.num_ref_idx_l0_default_active_minus1, 1);
        assert!(request
            .controls
            .iter()
            .all(|it| it.id != H264_SLICE_PARAMS && it.id != H264_PRED_WEIGHTS));
    }

    #[test]
    fn a_header_counts_no_added_bytes() {
        // An order count of 16 zero bits before a quantizer that begins with zeros makes two zero
        // bytes, and so an added 3.
        let mut format_sps = sequence_of(&film(PROFILE_H264_MAIN));
        format_sps.log2_max_frame_num_minus4 = 12;
        format_sps.log2_max_pic_order_cnt_lsb_minus4 = 12;
        let slice = Writer::default()
            .bits(0x65, 8)
            .golomb(0)
            .golomb(7)
            .golomb(3)
            .bits(0, 16);
        let nal = unit(slice.golomb(0).bits(0, 16).bits(0, 2).signed(40));
        // The unit's byte; 1 + 7 + 5 bits, the frame's number, 1, the order count, 2 and 13.
        let bits: usize = 8 + 1 + 7 + 5 + 16 + 1 + 16 + 2 + 13;
        assert!(nal.len() > bits.div_ceil(8), "no byte was added");
        let header = Header::read(&nal, &parameters(0), &format_sps, [0, 0]).unwrap();
        assert_eq!(header.bit_size as usize, bits);
        assert_eq!(header.order_bits, 16);
    }

    fn parameters(pic_fields: u32) -> PictureParametersH264 {
        read(&picture_bytes(pic_fields)).unwrap()
    }

    fn sequence_of(film: &Film) -> H264Sps {
        sequence(&parameters(0), film).unwrap()
    }

    #[test]
    fn a_cut_header_is_an_error() {
        let nal = unit(p_slice(0));
        let sps = sequence_of(&film(PROFILE_H264_MAIN));
        let header = Header::read(&nal, &parameters(ALL), &sps, [0, 0]).unwrap();
        // The header ends in the last byte: every shorter piece is too short.
        assert_eq!((header.bit_size as usize).div_ceil(8), nal.len());
        for end in 0..nal.len() {
            assert!(Header::read(&nal[..end], &parameters(ALL), &sps, [0, 0]).is_err());
        }
        // Commands without an end stop at their most, not at the end of the data.
        let endless = (0..13).fold(Writer::default(), |all, _| all.bits(u32::MAX, 32));
        let mut bytes = unit(endless);
        bytes.resize(1 << 16, 0xff);
        let mut bits = Bits::new(&bytes);
        let nothing = |_: &mut Bits, _| Ok(());
        assert!(changes(&mut bits, 3, nothing).is_err());
        assert!(bits.position() < 100);
    }

    #[test]
    fn what_cannot_be_decoded_is_refused_at_the_opening() {
        let start = |abilities: &Abilities, film: Film| H264::default().start(abilities, &film).map(|_| ());
        let all = all_controls();
        assert_eq!(start(&all, film(PROFILE_H264_CONSTRAINED_BASELINE)), Ok(()));
        // Plain Baseline: it may have slice groups.
        assert_eq!(start(&all, film(5)), Err(Refusal::Profile));
        let ten = Film {
            depth: 10,
            ..film(PROFILE_H264_HIGH10)
        };
        assert_eq!(start(&all, ten), Ok(()));
        assert_eq!(
            start(
                &all,
                Film {
                    depth: 10,
                    ..film(PROFILE_H264_HIGH)
                }
            ),
            Err(Refusal::Profile)
        );
        let mut without = all.clone();
        without.controls.remove(&H264_PROFILE);
        assert_eq!(start(&without, ten), Err(Refusal::Profile));
        assert_eq!(start(&without, film(PROFILE_H264_HIGH)), Ok(()));
        let mut only = all.clone();
        only.controls.get_mut(&H264_PROFILE).unwrap().choices = vec![H264_PROFILE_MAIN];
        assert_eq!(start(&only, film(PROFILE_H264_MAIN)), Ok(()));
        for other in [
            PROFILE_H264_CONSTRAINED_BASELINE,
            PROFILE_H264_HIGH,
            PROFILE_H264_HIGH10,
        ] {
            assert_eq!(start(&only, film(other)), Err(Refusal::Profile));
        }
        assert_eq!(
            start(
                &all,
                Film {
                    width: 17_000,
                    ..film(PROFILE_H264_MAIN)
                }
            ),
            Err(Refusal::Size)
        );
        let mut without = all.clone();
        without.controls.remove(&H264_SCALING_MATRIX);
        assert!(matches!(
            start(&without, film(PROFILE_H264_HIGH)),
            Err(Refusal::Decoder(_))
        ));
        assert_eq!(start(&without, film(PROFILE_H264_MAIN)), Ok(()));
        let mut without = by(DECODE_MODE_SLICE_BASED);
        without.controls.remove(&H264_PRED_WEIGHTS);
        assert!(matches!(
            start(&without, film(PROFILE_H264_MAIN)),
            Err(Refusal::Decoder(_))
        ));
        assert_eq!(start(&without, film(PROFILE_H264_CONSTRAINED_BASELINE)), Ok(()));
        let mut without = all.clone();
        without.controls.remove(&H264_DECODE_PARAMS);
        assert!(matches!(
            start(&without, film(PROFILE_H264_MAIN)),
            Err(Refusal::Decoder(_))
        ));
    }

    #[test]
    fn the_opening_has_a_sequence_of_the_films_size() {
        let ten = Film {
            depth: 10,
            ..film(PROFILE_H264_HIGH10)
        };
        let opening = H264::default().start(&all_controls(), &ten).unwrap();
        let sps: H264Sps = read(&opening.sequence.value).unwrap();
        assert_eq!(opening.sequence.id, H264_SPS);
        assert_eq!(
            (sps.pic_width_in_mbs_minus1, sps.pic_height_in_map_units_minus1),
            (119, 67)
        );
        assert_eq!(
            (sps.bit_depth_luma_minus8, sps.profile_idc, sps.level_idc),
            (2, 110, 40)
        );
    }

    #[test]
    fn what_shows_at_the_picture_is_refused_there() {
        let film = film(PROFILE_H264_HIGH);
        let fault = |change: &dyn Fn(&mut PictureParametersH264)| {
            let mut picture = parameters(0);
            change(&mut picture);
            sequence(&picture, &film).map(|_| ())
        };
        assert_eq!(fault(&|_| {}), Ok(()));
        assert_eq!(
            fault(&|it| it.seq_fields &= !(1 << 4)),
            Err(Fault::NotOffered("interlaced pictures"))
        );
        // 4:4:4, and 4:2:2. Monochrome is taken.
        assert!(matches!(
            fault(&|it| it.seq_fields |= 3),
            Err(Fault::NotOffered(_))
        ));
        assert!(matches!(
            fault(&|it| it.seq_fields ^= 3),
            Err(Fault::NotOffered(_))
        ));
        assert_eq!(fault(&|it| it.seq_fields &= !3), Ok(()));
        assert!(matches!(
            fault(&|it| it.bit_depth_chroma_minus8 = 2),
            Err(Fault::NotOffered(_))
        ));
        assert!(matches!(
            fault(&|it| it.picture_height_in_mbs_minus1 = 68),
            Err(Fault::Broken(_))
        ));
        assert!(matches!(
            fault(&|it| it.num_ref_frames = 17),
            Err(Fault::Broken(_))
        ));
    }

    #[test]
    fn a_missing_reference_is_stood_in_for_by_the_nearest() {
        let mut picture = parameters(0);
        let mut bytes = picture_bytes(0);
        references_bytes(&mut bytes);
        picture.references = read::<PictureParametersH264>(&bytes).unwrap().references;
        let sps = sequence_of(&film(PROFILE_H264_MAIN));
        // Surface 5 was never decoded: 7, at 65530, is nearer to its 65538 than 4 is.
        let known = References::new([(7, 100), (4, 300)]);
        let dpb = Dpb::new(&picture, &known, 2, &sps, false).unwrap();
        assert_eq!(
            dpb.entries.iter().map(|it| it.reference_ts).collect::<Vec<_>>(),
            [100, 100, 300]
        );
        // None at all: no predicted picture, but a picture of I slices goes on.
        let none = References::default();
        assert!(matches!(
            Dpb::new(&picture, &none, 2, &sps, false),
            Err(Fault::Reference)
        ));
        assert!(Dpb::new(&picture, &none, 2, &sps, true)
            .unwrap()
            .entries
            .is_empty());
        // A list that names a surface which is not among the references.
        let mut list: [PictureH264; 32] = std::array::from_fn(|_| zeroed());
        list[0].surface = 11;
        assert!(dpb.list(&list, Some(0)).is_err());
    }

    #[test]
    fn flat_matrices_are_none() {
        let mut format = H264::default();
        format.start(&all_controls(), &film(PROFILE_H264_HIGH)).unwrap();
        // With the 8x8 transform on, and off.
        let (on, off) = (parameters(1 << 4), parameters(0));
        let mut bytes = vec![16; 240];
        let sent = |bytes: &[u8]| Sent {
            matrix: Some(bytes.to_vec()),
            ..Default::default()
        };
        assert_eq!(format.matrix(&on, &sent(&bytes)).unwrap(), None);
        // The first of the second 4x4 list, and of the second 8x8 list.
        bytes[16] = 7;
        bytes[96 + 64] = 9;
        let matrix = format.matrix(&on, &sent(&bytes)).unwrap().unwrap();
        assert_eq!((matrix.list_4x4[1][0], matrix.list_4x4[0][0]), (7, 16));
        assert_eq!(matrix.list_8x8.map(|it| it[0]), [16, 9, 16, 9, 16, 9]);
        // Without the transform the 8x8 lists count as flat.
        let matrix = format.matrix(&off, &sent(&bytes)).unwrap().unwrap();
        assert_eq!(matrix.list_8x8.map(|it| it[0]), [16; 6]);
        assert!(format.matrix(&on, &sent(&bytes[..200])).is_err());
        format.takes_matrix = false;
        assert!(format.matrix(&on, &sent(&bytes)).is_err());
    }

    #[test]
    fn zeros_after_a_slice_are_not_part_of_it() {
        let mut format = H264::default();
        format.start(&all_controls(), &film(PROFILE_H264_MAIN)).unwrap();
        let slice = unit(idr_slice(6));
        // The slice's data, ended by a cabac_zero_word as a unit carries it.
        let unit = [&slice[..], &[0x12, 0, 0, 3]].concat();
        for zeros in 0..3 {
            let data = [&unit[..], &[0; 3][..zeros]].concat();
            let sent = Sent {
                picture: picture_bytes(0),
                matrix: None,
                slices: vec![Slice {
                    parameters: slice_bytes(data.len(), [0, 0], [&[], &[]]),
                    data: data.into(),
                }],
            };
            let requests = format.picture(&sent, &References::default()).unwrap();
            assert_eq!(requests[0].data, [&START_CODE[..], &unit].concat());
        }
    }

    #[test]
    fn every_listed_picture_is_asked_for() {
        let mut bytes = picture_bytes(0);
        references_bytes(&mut bytes);
        // One more, which the player lists as no reference.
        put_picture(&mut bytes, 36 + 108, 3, 0, 0, 0);
        let picture: PictureParametersH264 = read(&bytes).unwrap();
        let references = References::new(DECODED);
        let sps = sequence_of(&film(PROFILE_H264_MAIN));
        Dpb::new(&picture, &references, 2, &sps, false).unwrap();
        assert_eq!(references.asked().into_iter().collect::<Vec<_>>(), [3, 4, 5, 7]);
    }

    #[test]
    fn the_smallest_level_that_holds_it() {
        assert_eq!(level(11, 9, 4), 10);
        assert_eq!(level(11, 9, 5), 11);
        assert_eq!(level(22, 18, 1), 11);
        assert_eq!(level(80, 45, 5), 31);
        assert_eq!(level(120, 68, 4), 40);
        assert_eq!(level(120, 68, 5), 50);
        assert_eq!(level(240, 135, 5), 51);
        assert_eq!(level(240, 135, 6), 60);
        // Too wide for the small levels, though its area is not.
        assert_eq!(level(200, 1, 1), 32);
        assert_eq!(level(480, 270, 16), 62);
    }

    fn main_film(abilities: &Abilities) -> H264 {
        let mut format = H264::default();
        format.start(abilities, &film(PROFILE_H264_MAIN)).unwrap();
        format
    }

    /// One picture of these slices, each listing the same three references.
    fn outcome(picture_change: &dyn Fn(&mut Sent), nals: &[Vec<u8>]) -> Result<(), Fault> {
        let mut sent = p_picture(nals);
        picture_change(&mut sent);
        main_film(&all_controls())
            .picture(&sent, &References::new(DECODED))
            .map(|_| ())
    }

    #[test]
    fn whole_pictures_need_start_codes() {
        let mut without = all_controls();
        without.controls.get_mut(&H264_START_CODE).unwrap().choices = vec![START_CODE_NONE];
        let opening = H264::default().start(&without, &film(PROFILE_H264_MAIN)).unwrap();
        assert_eq!(
            opening.ways[0].value,
            (DECODE_MODE_SLICE_BASED as i32).to_le_bytes()
        );
        without.controls.get_mut(&H264_DECODE_MODE).unwrap().choices = vec![DECODE_MODE_FRAME_BASED];
        assert!(matches!(
            H264::default().start(&without, &film(PROFILE_H264_MAIN)),
            Err(Refusal::Decoder(_))
        ));
        // And slices one by one only without them.
        let mut with = by(DECODE_MODE_SLICE_BASED);
        with.controls.get_mut(&H264_START_CODE).unwrap().choices = vec![START_CODE_ANNEX_B];
        assert!(matches!(
            H264::default().start(&with, &film(PROFILE_H264_MAIN)),
            Err(Refusal::Decoder(_))
        ));
    }

    #[test]
    fn weights_need_their_control_slice_by_slice() {
        let mut abilities = by(DECODE_MODE_SLICE_BASED);
        abilities.controls.remove(&H264_PRED_WEIGHTS);
        let mut format = H264::default();
        format
            .start(&abilities, &film(PROFILE_H264_CONSTRAINED_BASELINE))
            .unwrap();
        assert_eq!(
            format.picture(&p_picture(&[unit(p_slice(0))]), &References::new(DECODED)),
            Err(Fault::NotOffered("weighted prediction"))
        );
    }

    #[test]
    fn a_surface_alone_names_a_reference_only_if_it_has_one_entry() {
        let mut format = H264::default();
        format
            .start(&by(DECODE_MODE_SLICE_BASED), &film(PROFILE_H264_HIGH))
            .unwrap();
        // The list's first place names surface 5 with this number, its third the surface's number 0.
        let mut played = |number: u8, is_twice: bool| {
            let mut sent = p_picture(&[unit(p_slice(0))]);
            sent.slices[0].parameters[32] = number;
            if is_twice {
                sent.picture[36 + 72] = 5;
                sent.slices[0].parameters[100] = 5;
            }
            format.picture(&sent, &References::new(DECODED)).map(|_| ())
        };
        assert_eq!(played(9, false), Ok(()));
        assert_eq!(played(1, true), Ok(()));
        assert_eq!(played(9, true), Err(Fault::Broken("a slice's lists")));
    }

    #[test]
    fn slices_that_all_name_the_same_bytes_are_refused_before_a_copy() {
        // One slice, and data up to a MiB, which is the decoder's room.
        let mut data = unit(idr_slice(6));
        data.resize(1 << 20, 1);
        let slice = Slice {
            parameters: slice_bytes(data.len(), [0, 0], [&[], &[]]),
            data: data.into(),
        };
        // Whole pictures, and slice by slice.
        for mode in [DECODE_MODE_FRAME_BASED, DECODE_MODE_SLICE_BASED] {
            let mut abilities = by(mode);
            abilities.room = 1 << 20;
            // A start code goes before each slice of a whole picture.
            if mode == DECODE_MODE_FRAME_BASED {
                abilities.room += START_CODE.len();
            }
            let mut format = main_film(&abilities);
            let mut translate = |count: usize| {
                let sent = Sent {
                    picture: picture_bytes(0),
                    matrix: None,
                    slices: vec![slice.clone(); count],
                };
                format.picture(&sent, &References::default())
            };
            assert!(translate(1).is_ok());
            assert!(matches!(translate(1000), Err(Fault::Broken(_))));
        }
    }

    #[test]
    fn what_a_film_does_not_use_is_not_held_against_it() {
        let film = film(PROFILE_H264_HIGH);
        let of = |fields: u32, chroma_depth: u8| {
            let mut picture = parameters(0);
            picture.seq_fields = fields;
            picture.bit_depth_chroma_minus8 = chroma_depth;
            sequence(&picture, &film)
        };
        // 4:2:0, frames only, 8 bits of frame numbers; the order count's type at bit 12.
        let plain = 1 | 1 << 4 | 4 << 8;
        let unused = 13 << 14 | 1 << 18 | 1 << 5;
        for order_type in [1u32, 2] {
            let sps = of(plain | unused | order_type << 12, 0).unwrap();
            assert_eq!(sps.log2_max_pic_order_cnt_lsb_minus4, 0);
            assert_eq!(sps.flags & H264_SPS_MB_ADAPTIVE_FRAME_FIELD, 0);
            assert_eq!(
                sps.flags & H264_SPS_DELTA_PIC_ORDER_ALWAYS_ZERO != 0,
                order_type == 1
            );
        }
        assert!(of(plain | unused, 0).is_err());
        // A monochrome film's depth of colour, and one that has colour.
        assert_eq!(of(plain & !3, 4).unwrap().bit_depth_chroma_minus8, 0);
        assert!(of(plain, 4).is_err());
    }

    #[test]
    fn slices_of_two_pictures_are_refused() {
        let same = [unit(p_slice(0)), unit(p_slice(9))];
        assert_eq!(outcome(&|_| {}, &same), Ok(()));
        // The second slice names parameter set 1, and then frame number 3.
        let second = |set: u32, number: u32| {
            let other = Writer::default()
                .bits(0x41, 8)
                .golomb(9)
                .golomb(0)
                .golomb(set)
                .bits(number, 8);
            let other = other.bits(12, 8).signed(-2).bits(0, 1).bits(0, 1);
            let other = marked(other.golomb(0).golomb(0).bits(0, 2));
            unit(other.golomb(0).signed(0).golomb(1).bits(0x55, 8))
        };
        assert_eq!(outcome(&|_| {}, &[unit(p_slice(0)), second(0, 2)]), Ok(()));
        for (set, number) in [(1, 2), (0, 3)] {
            assert_eq!(
                outcome(&|_| {}, &[unit(p_slice(0)), second(set, number)]),
                Err(Fault::Broken("slices that are not of one picture"))
            );
        }
    }

    #[test]
    fn numbers_out_of_range_are_not_passed_on() {
        let nals = [unit(p_slice(0))];
        assert_eq!(outcome(&|_| {}, &nals), Ok(()));
        // pic_init_qp, pic_init_qs, and the two chroma offsets: at its limit, and beyond it.
        for (at, value) in [(628, 25i8), (628, -21), (629, -26), (630, 12), (631, -12)] {
            assert_eq!(
                outcome(&|sent| sent.picture[at] = value as u8, &nals),
                Ok(()),
                "byte {at}"
            );
        }
        for (at, value) in [(628, 26i8), (628, -22), (629, -27), (630, 13), (631, -13)] {
            assert_eq!(
                outcome(&|sent| sent.picture[at] = value as u8, &nals),
                Err(Fault::Broken("the picture set's numbers")),
                "byte {at}"
            );
        }
        // weighted_bipred_idc 3.
        assert_eq!(
            outcome(&|sent| sent.picture[632] |= 3 << 2, &nals),
            Err(Fault::Broken("the picture set's numbers"))
        );
        assert_eq!(
            outcome(&|sent| sent.picture[624] = 1, &nals),
            Err(Fault::NotOffered("slice groups"))
        );
        // field_pic_flag, and a current picture that is one field.
        for (at, value) in [(632, 1u8 << 5), (8, PICTURE_H264_TOP_FIELD as u8)] {
            assert_eq!(
                outcome(&|sent| sent.picture[at] |= value, &nals),
                Err(Fault::NotOffered("interlaced pictures"))
            );
        }
        // The first reference: both marks, then a frame number of nine bits.
        assert_eq!(
            outcome(&|sent| sent.picture[36 + 8] = (SHORT | LONG) as u8, &nals),
            Err(Fault::Broken("a reference marked twice"))
        );
        assert_eq!(
            outcome(&|sent| sent.picture[36 + 5] = 1, &nals),
            Err(Fault::Broken("a frame's number"))
        );
        let zero = |sent: &mut Sent| {
            let mut lists = vec![16; 240];
            lists[200] = 0;
            sent.matrix = Some(lists);
        };
        let mut format = H264::default();
        format.start(&all_controls(), &film(PROFILE_H264_HIGH)).unwrap();
        let mut sent = p_picture(&nals);
        zero(&mut sent);
        // The zero is in an 8x8 list: nothing uses it until the transform is on.
        assert!(format.picture(&sent, &References::new(DECODED)).is_ok());
        sent.picture[632] |= 1 << 4;
        assert_eq!(
            format.picture(&sent, &References::new(DECODED)),
            Err(Fault::Broken("a zero in a scaling matrix"))
        );
    }

    #[test]
    fn ten_bits_start_from_the_streams_quantizers() {
        let ten = Film {
            depth: 10,
            ..film(PROFILE_H264_HIGH10)
        };
        let mut format = H264::default();
        format.start(&all_controls(), &ten).unwrap();
        // What FFmpeg sends for a stream that says -3 and 0, then each limit and beyond it.
        let mut given = |qp: i8, qs: i8| {
            let nal = unit(idr_slice(6));
            let mut picture = picture_bytes(0);
            // The two depths, and the two quantizers.
            picture[616..618].copy_from_slice(&[2, 2]);
            picture[628..630].copy_from_slice(&[qp as u8, qs as u8]);
            let sent = Sent {
                picture,
                matrix: None,
                slices: vec![Slice {
                    parameters: slice_bytes(nal.len(), [0, 0], [&[], &[]]),
                    data: nal.into(),
                }],
            };
            let requests = format.picture(&sent, &References::default()).ok()?;
            let pps: H264Pps = value(&requests[0], H264_PPS);
            Some((pps.pic_init_qp_minus26, pps.pic_init_qs_minus26))
        };
        assert_eq!(given(9, 12), Some((-3, 0)));
        // The slice adds 4: 51 is the most that it may come to.
        assert_eq!(given(33, 37), Some((21, 25)));
        assert_eq!(given(-26, -14), Some((-38, -26)));
        for (qp, qs) in [(34, 12), (38, 12), (-27, 12), (9, 38), (9, -15)] {
            assert_eq!(given(qp, qs), None, "{qp} {qs}");
        }
    }

    #[test]
    fn switching_slices_weights_too_large_and_empty_slices_are_refused() {
        let sps = sequence_of(&film(PROFILE_H264_MAIN));
        let read = |slice: Writer, fields: u32| Header::read(&unit(slice), &parameters(fields), &sps, [0, 0]);
        let start = |kind: u32| {
            Writer::default()
                .bits(0x41, 8)
                .golomb(0)
                .golomb(kind)
                .golomb(0)
                .bits(2, 8)
        };
        for kind in [SLICE_SP, SLICE_SI, SLICE_SP + 5] {
            assert_eq!(
                read(start(kind), 0).map(|_| ()),
                Err(Fault::NotOffered("switching slices"))
            );
        }
        // A P slice with one reference whose luma weight is 128.
        let weighted = |weight: i32| {
            start(0)
                .bits(12, 8)
                .bits(0, 1)
                .bits(0, 1)
                .golomb(0)
                .golomb(0)
                .bits(1, 1)
                .signed(weight)
                .signed(0)
                .bits(0, 1)
                .bits(0, 1)
                .signed(0)
                .bits(0x55, 8)
        };
        assert!(read(weighted(127), WEIGHTED).is_ok());
        assert!(read(weighted(128), WEIGHTED).is_err());
        // Changes to the list: command 2 and the end are taken, command 4 is none.
        let changed = |command: u32| {
            // The list's own length is the default; then the flag of the changes.
            let slice = start(0).bits(12, 8).bits(0, 1).bits(1, 1);
            let slice = slice.golomb(command).golomb(0).golomb(3).bits(0, 1);
            read(slice.signed(0).bits(0x55, 8), 0).map(|_| ())
        };
        assert_eq!(changed(2), Ok(()));
        assert_eq!(changed(4), Err(Fault::Broken("the changes to a list")));
        // An I slice whose header fills four bytes exactly: nothing follows it.
        let bare = Writer::default()
            .bits(0x01, 8)
            .golomb(0)
            .golomb(2)
            .golomb(0)
            .bits(2, 8)
            .bits(12, 8)
            .signed(1);
        let nal = unit(bare);
        // 32 bits, and then the byte that the writer ends with.
        assert_eq!(nal.len(), 5);
        assert!(Header::read(&nal[..4], &parameters(0), &sps, [0, 0]).is_err());
        assert!(Header::read(&nal, &parameters(0), &sps, [0, 0]).is_ok());
    }

    #[test]
    fn a_stand_in_is_noted() {
        let mut format = main_film(&all_controls());
        let nals = [unit(p_slice(0))];
        format
            .picture(&p_picture(&nals), &References::new(DECODED))
            .unwrap();
        assert!(!format.had_stand_in);
        format
            .picture(&p_picture(&nals), &References::new([(7, 100), (4, 300)]))
            .unwrap();
        assert!(format.had_stand_in);
    }

    #[test]
    fn the_fuzz_targets_film_is_translated_whole() {
        let film = start::recording();
        let play = |abilities: &Abilities| -> Vec<Vec<Request>> {
            let played = film.play(&mut H264::default(), abilities).unwrap();
            played.into_iter().map(Result::unwrap).collect()
        };
        let whole = play(&by(DECODE_MODE_FRAME_BASED));
        let by_slice = play(&by(DECODE_MODE_SLICE_BASED));
        let count = |all: &[Vec<Request>]| all.iter().map(Vec::len).collect::<Vec<_>>();
        assert_eq!((count(&whole), count(&by_slice)), (vec![1; 3], vec![2, 1, 1]));
        for (requests, (_, sent)) in by_slice.iter().zip(&film.pictures) {
            for (request, slice) in requests.iter().zip(&sent.slices) {
                let its: H264SliceParams = value(request, H264_SLICE_PARAMS);
                // The film has 8 bytes of data after what the header was written to, so it was
                // read to its end.
                assert_eq!(its.header_bit_size as usize / 8 + 1, slice.data.len() - 8);
            }
        }
        // The last one refers to both others, the first as a long-term picture.
        let last: H264SliceParams = value(&by_slice[2][0], H264_SLICE_PARAMS);
        let places = |list: &[H264Reference; 32]| [list[0].index, list[1].index];
        assert_eq!(
            (places(&last.ref_pic_list0), places(&last.ref_pic_list1)),
            ([0, 1], [1, 0])
        );
        let decode: H264DecodeParams = value(&whole[2][0], H264_DECODE_PARAMS);
        assert_eq!(
            decode.dpb[1].flags,
            H264_DPB_VALID | H264_DPB_ACTIVE | H264_DPB_LONG_TERM
        );
        assert!(whole[2][0].controls.iter().any(|it| it.id == H264_SCALING_MATRIX));
    }
}
