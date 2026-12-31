// A small H.264 film as a player would send it, made by hand: the fuzz target starts from it, and
// ordinary tests hold that it translates whole. Three pictures of 8 by 6 macroblocks: an IDR picture
// in two slices; a P picture that refers to it and makes it a long-term one; and a B picture that
// refers to both. Most of what a slice's header may hold is switched on.
use video_translator::border::va_abi::*;
use video_translator::formats::{Film, Sent, Slice};
use video_translator::recording::{Recording, Writer};
use video_translator::sent;

pub const FILM: Film = Film {
    profile: PROFILE_H264_HIGH,
    width: 128,
    height: 96,
    depth: 8,
};

/// seq_fields: 4:2:0, frames only, 8x8 inference, 8 bits of frame numbers and of order counts.
pub const SEQUENCE: u32 = 1 | 1 << 4 | 1 << 6 | 4 << 8 | 4 << 14;
/// pic_fields: CABAC, both kinds of weights, 8x8 blocks, intra that looks at intra only, an order
/// count for the bottom field, the filter's settings and redundant pictures.
const PICTURE_FIELDS: u32 = 1 | 1 << 1 | 1 << 2 | 1 << 4 | 1 << 6 | 1 << 7 | 1 << 8 | 1 << 9;

/// A slice's unit: these bytes, with a 3 put where they look like a start code (7.4.1).
pub fn unit(header: Writer) -> Vec<u8> {
    let mut out = Vec::new();
    let mut zeros = 0;
    for it in header.end() {
        if zeros >= 2 && it <= 3 {
            out.push(3);
            zeros = 0;
        }
        zeros = if it == 0 { zeros + 1 } else { 0 };
        out.push(it);
    }
    out
}

/// VAPictureH264 at `at`; the bottom field's order count is one more than the top's.
pub fn put_picture(into: &mut [u8], at: usize, surface: u32, frame_idx: u32, flags: u32, order: i32) {
    let fields = [surface, frame_idx, flags, order as u32, (order + 1) as u32];
    for (to, value) in into[at..at + 20].chunks_mut(4).zip(fields) {
        to.copy_from_slice(&value.to_le_bytes());
    }
}

/// A picture, and what it refers to: each surface, its number and its use.
fn picture(surface: u32, number: u16, order: i32, references: &[(u32, u32, u32)]) -> Vec<u8> {
    let mut picture = sent!(PictureParametersH264 {
        picture_width_in_mbs_minus1: 7,
        picture_height_in_mbs_minus1: 5,
        num_ref_frames: 4,
        seq_fields: SEQUENCE,
        chroma_qp_index_offset: -2,
        second_chroma_qp_index_offset: 3,
        pic_fields: PICTURE_FIELDS,
        frame_num: number,
    });
    let size = std::mem::size_of::<PictureH264>();
    put_picture(&mut picture, 0, surface, number as u32, 0, order);
    let none = (INVALID_SURFACE, 0, PICTURE_H264_INVALID);
    let all = references.iter().copied().chain([none; 16]).take(16);
    for (at, (surface, number, flags)) in all.enumerate() {
        put_picture(&mut picture, size * (at + 1), surface, number, flags, 65_536 + number as i32 * 2);
    }
    picture
}

/// A slice with these lists, of surfaces and their numbers.
fn slice(header: Writer, lists: [&[(u32, u32)]; 2]) -> Slice {
    let data: Vec<u8> = unit(header).into_iter().chain([0x5a; 8]).collect();
    let mut parameters = sent!(SliceParametersH264 {
        slice_data_size: data.len() as u32,
        num_ref_idx_l0_active_minus1: lists[0].len().saturating_sub(1) as u8,
        num_ref_idx_l1_active_minus1: lists[1].len().saturating_sub(1) as u8,
    });
    let size = std::mem::size_of::<PictureH264>();
    let from = [
        std::mem::offset_of!(SliceParametersH264, list_0),
        std::mem::offset_of!(SliceParametersH264, list_1),
    ];
    for (from, list) in from.into_iter().zip(lists) {
        for at in 0..32 {
            let (surface, number) = list.get(at).copied().unwrap_or((INVALID_SURFACE, 0));
            put_picture(&mut parameters, from + size * at, surface, number, 0, 0);
        }
    }
    Slice {
        parameters,
        data: data.into(),
    }
}

/// An IDR slice from this macroblock on: I, frame number 0, the filter's offsets 1 and -1.
fn first(macroblock: u32) -> Writer {
    let it = Writer::default().bits(0x65, 8).golomb(macroblock).golomb(7).golomb(0).bits(0, 8);
    // idr_pic_id, the order count, redundant_pic_cnt, the two flags of the marking.
    let it = it.golomb(1).bits(0, 8).signed(0).golomb(0).bits(0, 2);
    it.signed(-2).golomb(0).signed(1).signed(-1)
}

/// A P slice with one reference: the list changed, weights, and the reference made long-term.
fn second() -> Writer {
    let it = Writer::default().bits(0x41, 8).golomb(0).golomb(0).golomb(0).bits(1, 8);
    let it = it.bits(2, 8).signed(0).golomb(0);
    // A list of its own length, one entry, one change.
    let it = it.bits(1, 1).golomb(0).bits(1, 1).golomb(0).golomb(0).golomb(3);
    // Weights: the denominators, then luma and chroma.
    let it = it.golomb(5).golomb(4).bits(1, 1).signed(40).signed(-7);
    let it = it.bits(1, 1).signed(20).signed(2).signed(12).signed(-4);
    // Marking: the picture one before becomes long-term picture 0.
    let it = it.bits(1, 1).golomb(3).golomb(0).golomb(0).golomb(0);
    it.golomb(1).signed(-5).golomb(0).signed(2).signed(-3)
}

/// A B slice that nothing refers to, with two entries in each list and the filter off.
fn third() -> Writer {
    let it = Writer::default().bits(0x01, 8).golomb(0).golomb(1).golomb(0).bits(2, 8);
    let it = it.bits(1, 8).signed(0).golomb(0);
    // Spatial motion; lists of its own length, as they are.
    let it = it.bits(1, 1).bits(1, 1).golomb(1).golomb(1).bits(0, 2);
    let mut it = it.golomb(6).golomb(6);
    for _ in 0..4 {
        it = it.bits(1, 1).signed(-3).signed(4).bits(0, 1);
    }
    it.golomb(2).signed(3).golomb(1)
}

pub fn recording() -> Recording {
    let short = PICTURE_H264_SHORT_TERM_REFERENCE;
    let long = PICTURE_H264_LONG_TERM_REFERENCE;
    let pictures = [
        (
            picture(5, 0, 65_536, &[]),
            vec![slice(first(0), [&[], &[]]), slice(first(24), [&[], &[]])],
        ),
        (
            picture(6, 1, 65_540, &[(5, 0, short)]),
            vec![slice(second(), [&[(5, 0)], &[]])],
        ),
        (
            picture(7, 2, 65_538, &[(6, 1, short), (5, 0, long)]),
            vec![slice(third(), [&[(6, 1), (5, 0)], &[(5, 0), (6, 1)]])],
        ),
    ];
    // Lists that are not flat, so they are handed on.
    let matrix = Some(vec![17; std::mem::size_of::<MatrixH264>()]);
    let sent = pictures.into_iter().zip(5..).map(|((picture, slices), surface)| {
        (
            surface,
            Sent {
                picture,
                matrix: matrix.clone(),
                slices,
            },
        )
    });
    Recording {
        film: FILM,
        pictures: sent.collect(),
    }
}
