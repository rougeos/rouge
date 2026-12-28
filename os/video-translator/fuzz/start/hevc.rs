// A small HEVC film as a player would send it, made by hand: the fuzz target starts from it, and
// ordinary tests hold that it translates whole. Three pictures of four blocks of 64: one of its own in
// two slices, the second dependent; one that refers to it; and one that refers to both, to the first
// as a long-term picture. Most of what a slice's header may hold is switched on.
use video_translator::border::va_abi::*;
use video_translator::formats::{Film, Sent, Slice};
use video_translator::recording::{Recording, Writer};
use video_translator::sent;

pub const FILM: Film = Film {
    profile: PROFILE_HEVC_MAIN,
    width: 128,
    height: 128,
    depth: 8,
};

const B: u32 = 0;
const P: u32 = 1;
const I: u32 = 2;

/// pic_fields: 4:2:0, scaling lists, both kinds of weights, rows of blocks that start by themselves,
/// and the filter across slices.
const PICTURE_FIELDS: u32 = 1 | 1 << 4 | 1 << 11 | 1 << 12 | 1 << 15 | 1 << 16;
/// slice_parsing_fields: changed lists, long-term pictures, motion from other pictures, a choice of
/// tables, an output flag, dependent slices, offsets for colour, both offsets after the filter, a
/// filter of the slice's own, and an extension.
const SLICE_FIELDS: u32 = 0x1ff | 1 << 10;

/// A picture that `order` names, and what it refers to: each surface, its order and its use.
fn picture(surface: u32, order: i32, idr: bool, references: &[(u32, i32, u32)], set_bits: u32) -> Vec<u8> {
    let mut picture = sent!(PictureParametersHevc {
        pic_width_in_luma_samples: 128,
        pic_height_in_luma_samples: 128,
        pic_fields: PICTURE_FIELDS,
        sps_max_dec_pic_buffering_minus1: 4,
        log2_diff_max_min_luma_coding_block_size: 3,
        log2_diff_max_min_transform_block_size: 3,
        max_transform_hierarchy_depth_intra: 1,
        max_transform_hierarchy_depth_inter: 1,
        slice_parsing_fields: SLICE_FIELDS | if idr { 3 << 11 } else { 0 },
        log2_max_pic_order_cnt_lsb_minus4: 4,
        num_short_term_ref_pic_sets: 1,
        st_rps_bits: set_bits,
    });
    let none = (INVALID_SURFACE, 0, PICTURE_HEVC_INVALID);
    let all = [(surface, order, 0)].into_iter().chain(references.iter().copied());
    let places = picture.as_chunks_mut::<{ std::mem::size_of::<PictureHevc>() }>().0;
    for (to, (surface, order, flags)) in places.iter_mut().zip(all.chain([none; 16])).take(16) {
        to[..4].copy_from_slice(&surface.to_le_bytes());
        to[4..8].copy_from_slice(&order.to_le_bytes());
        to[8..12].copy_from_slice(&flags.to_le_bytes());
    }
    picture
}

/// What stands in a slice's header, and in the parameters that the player reads from it.
struct Header {
    unit: u32,
    kind: u32,
    order: u32,
    /// The slice's block, and whether it is a dependent one.
    at: Option<(u32, bool)>,
    /// The earlier pictures: this many short-term ones, each one picture back from the last; and the
    /// order of a long-term one.
    back: u32,
    long_term: Option<u32>,
}

/// st_ref_pic_set() of a slice, as it stands in the header (7.3.7).
fn set(back: u32) -> Vec<(u32, u32)> {
    // Not told from another set.
    let mut bits = vec![(0, 1)];
    bits.extend(Writer::golomb_bits(back));
    bits.extend(Writer::golomb_bits(0));
    for _ in 0..back {
        bits.extend(Writer::golomb_bits(0));
        bits.push((1, 1));
    }
    bits
}

fn slice(header: &Header) -> Slice {
    let Header { unit, kind, order, at, back, long_term } = *header;
    let is_idr = unit == 19;
    let (block, is_dependent) = at.unwrap_or_default();
    let mut it = Writer::default().bits(0, 1).bits(unit, 6).bits(0, 6).bits(1, 3);
    it = it.bits(at.is_none() as u32, 1);
    if is_idr {
        it = it.bits(0, 1);
    }
    it = it.golomb(0);
    if at.is_some() {
        it = it.bits(is_dependent as u32, 1).bits(block, 2);
    }
    if !is_dependent {
        it = it.golomb(kind).bits(1, 1);
        if !is_idr {
            it = it.bits(order, 8).bits(0, 1);
            for (value, count) in set(back) {
                it = it.bits(value, count);
            }
            it = it.golomb(long_term.is_some() as u32);
            if let Some(order) = long_term {
                it = it.bits(order, 8).bits(1, 1).bits(0, 1);
            }
            // Motion from another picture.
            it = it.bits(1, 1);
        }
        it = it.bits(3, 2);
        if kind != I {
            let used = back + long_term.is_some() as u32;
            // As many entries as pictures, in each list.
            it = it.bits(1, 1).golomb(used - 1);
            if kind == B {
                it = it.golomb(used - 1);
            }
            if used > 1 {
                // The first list as it is; the second turned round.
                it = it.bits(0, 1);
                if kind == B {
                    it = it.bits(1, 1).bits(1, 1).bits(0, 1);
                }
            }
            if kind == B {
                it = it.bits(1, 1);
            }
            it = it.bits(0, 1);
            if kind == B {
                it = it.bits(1, 1);
            }
            if used > 1 {
                it = it.golomb(1);
            }
            // Weights: both scales, and for each list one entry with a weight and an offset.
            it = it.golomb(6).signed(-1);
            for _ in 0..if kind == B { 2 } else { 1 } {
                it = it.bits(1, 1).bits(0, used - 1).bits(0, used).signed(-3).signed(4);
            }
            it = it.golomb(2);
        }
        it = it.signed(-2).signed(1).signed(-1);
        // The slice's own filter: on, with two offsets; and across slices.
        it = it.bits(1, 1).bits(0, 1).signed(1).signed(-1).bits(1, 1);
    }
    // One entry point of 8 bits, and an extension of one byte.
    let head = it.golomb(1).golomb(7).bits(3, 8).golomb(1).bits(0xa5, 8).end();
    let used = back + long_term.is_some() as u32;
    let parameters = if is_dependent {
        sent!(SliceParametersHevc {
            slice_data_size: head.len() as u32 + 8,
            slice_segment_address: block,
            flags: 1 << 1,
        })
    } else {
        let mut parameters = sent!(SliceParametersHevc {
            slice_data_size: head.len() as u32 + 8,
            slice_segment_address: block,
            flags: kind << 2 | 3 << 6 | 1 << 8 | 1 << 13 | if is_idr { 0 } else { 1 << 10 | 1 << 12 },
            collocated_ref_idx: if kind == I { 0xff } else { used as u8 - 1 },
            num_ref_idx_l0_active_minus1: used.saturating_sub(1) as u8,
            num_ref_idx_l1_active_minus1: if kind == B { used as u8 - 1 } else { 0 },
            slice_qp_delta: -2,
            slice_cb_qp_offset: 1,
            slice_cr_qp_offset: -1,
            slice_beta_offset_div2: 1,
            slice_tc_offset_div2: -1,
            luma_log2_weight_denom: 6,
            delta_chroma_log2_weight_denom: -1,
            five_minus_max_num_merge_cand: 2,
        });
        let lists = std::mem::offset_of!(SliceParametersHevc, lists);
        parameters[lists..lists + 30].fill(0xff);
        for at in 0..used as usize {
            parameters[lists + at] = at as u8;
            parameters[lists + 15 + at] = (used as usize - 1 - at) as u8;
        }
        parameters
    };
    let data = head.into_iter().chain([0x5a; 8]).collect();
    Slice { parameters, data }
}

pub fn recording() -> Recording {
    let first = Header { unit: 19, kind: I, order: 0, at: None, back: 0, long_term: None };
    let rest = Header { at: Some((2, true)), ..first };
    let second = Header { unit: 1, kind: P, order: 1, back: 1, ..first };
    let third = Header { kind: B, order: 2, long_term: Some(0), ..second };
    let size = |back| set(back).iter().map(|(_, count)| count).sum();
    let before = PICTURE_HEVC_RPS_ST_CURR_BEFORE;
    let long = PICTURE_HEVC_LONG_TERM_REFERENCE | PICTURE_HEVC_RPS_LT_CURR;
    let pictures = [
        (picture(5, 0, true, &[], 0), vec![slice(&first), slice(&rest)]),
        (picture(6, 1, false, &[(5, 0, before)], size(1)), vec![slice(&second)]),
        (picture(7, 2, false, &[(6, 1, before), (5, 0, long)], size(1)), vec![slice(&third)]),
    ];
    let matrix = Some(vec![16; std::mem::size_of::<MatrixHevc>()]);
    let sent = pictures.into_iter().zip(5..).map(|((picture, slices), surface)| {
        (surface, Sent { picture, matrix: matrix.clone(), slices })
    });
    Recording { film: FILM, pictures: sent.collect() }
}
