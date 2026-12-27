//! Three pictures whose parameters, matrices and slices are damaged by the fuzzer, starting from
//! sane ones.
#![no_main]
use video_translator::border::kernel_abi::*;
use video_translator::border::va_abi::*;
use video_translator::formats::{h264::H264, Ability, Film, Sent, Slice};
use video_translator::recording::{decoder, Recording};

const PICTURE: usize = std::mem::size_of::<PictureParametersH264>();
const SLICE: usize = std::mem::size_of::<SliceParametersH264>();
const CONTROLS: [u32; 8] = [
    H264_DECODE_MODE,
    H264_START_CODE,
    H264_SPS,
    H264_PPS,
    H264_SCALING_MATRIX,
    H264_PRED_WEIGHTS,
    H264_SLICE_PARAMS,
    H264_DECODE_PARAMS,
];

/// `base`, changed by the bytes taken from `from`. No bytes left: as it was.
fn damaged(mut base: Vec<u8>, from: &mut &[u8]) -> Vec<u8> {
    let (now, rest) = from.split_at(base.len().min(from.len()));
    base.iter_mut().zip(now).for_each(|(to, by)| *to ^= by);
    *from = rest;
    base
}

libfuzzer_sys::fuzz_target!(|bytes: &[u8]| {
    // The first byte picks the decoder's way of taking slices.
    let Some((way, mut from)) = bytes.split_first() else {
        return;
    };
    let mut picture = vec![0; PICTURE];
    for at in 0..16 {
        // Its references: surfaces 0, 1, 2 and so on, all short-term.
        let place = 36 * (at + 1);
        picture[place] = at as u8;
        picture[place + 4] = at as u8;
        picture[place + 8] = PICTURE_H264_SHORT_TERM_REFERENCE as u8;
    }
    // 640 x 480, four references, 4:2:0, frames only, 4 + 4 bits of frame numbers and counts;
    // weights and the filter's settings on.
    picture[612] = 39;
    picture[614] = 29;
    picture[618] = 4;
    picture[620..624].copy_from_slice(&(1u32 | 1 << 4 | 1 << 6 | 4 << 8 | 4 << 14).to_le_bytes());
    picture[632..636].copy_from_slice(&(1u32 | 1 << 1 | 1 << 2 | 1 << 8).to_le_bytes());
    picture[636] = 2;
    let picture = damaged(picture, &mut from);
    let mut slice = vec![0; SLICE];
    slice[0] = 64;
    // Three places in each list.
    slice[18] = 2;
    slice[19] = 2;
    for list in [28, 1180] {
        for at in 0..32 {
            slice[list + 36 * at] = at as u8;
        }
    }
    let parameters = damaged(slice, &mut from);
    let matrix = damaged(vec![16; 240], &mut from);
    // The header of a P slice: its unit's byte, then numbers.
    let mut data = vec![0; 64];
    data[..6].copy_from_slice(&[0x41, 0xe0, 0x41, 0x82, 0x49, 0x24]);
    let data = damaged(data, &mut from).into_iter().chain(from.iter().copied()).collect();
    let slice = Slice { parameters, data };
    let sent = Sent {
        picture,
        matrix: Some(matrix),
        slices: vec![slice.clone(), slice],
    };
    let film = Film { profile: PROFILE_H264_HIGH, width: 640, height: 480, depth: 8 };
    let mut abilities = decoder(&CONTROLS, 1);
    let mode = if way & 1 == 0 { DECODE_MODE_FRAME_BASED } else { DECODE_MODE_SLICE_BASED };
    abilities.controls.insert(H264_DECODE_MODE, Ability { choices: vec![mode], ..Default::default() });
    let pictures = (0..3).map(|surface| (surface, sent.clone())).collect();
    let _ = Recording { film, pictures }.play(&mut H264::default(), &abilities);
});
