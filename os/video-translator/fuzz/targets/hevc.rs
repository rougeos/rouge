//! Three pictures whose parameters and slices are damaged by the fuzzer, starting from sane ones.
#![no_main]
use video_translator::border::kernel_abi::*;
use video_translator::border::va_abi::*;
use video_translator::formats::{hevc::Hevc, Film, Sent, Slice};
use video_translator::recording::{decoder, Recording};

const PICTURE: usize = std::mem::size_of::<PictureParametersHevc>();
const SLICE: usize = std::mem::size_of::<SliceParametersHevc>();
const CONTROLS: [u32; 8] = [
    HEVC_SPS,
    HEVC_PPS,
    HEVC_SLICE_PARAMS,
    HEVC_SCALING_MATRIX,
    HEVC_DECODE_PARAMS,
    HEVC_DECODE_MODE,
    HEVC_START_CODE,
    HEVC_ENTRY_POINT_OFFSETS,
];

/// `base`, changed by the bytes taken from `from`. No bytes left: as it was.
fn damaged(mut base: Vec<u8>, from: &mut &[u8]) -> Vec<u8> {
    let (now, rest) = from.split_at(base.len().min(from.len()));
    base.iter_mut().zip(now).for_each(|(to, by)| *to ^= by);
    *from = rest;
    base
}

libfuzzer_sys::fuzz_target!(|bytes: &[u8]| {
    let mut from = bytes;
    let mut picture = vec![0; PICTURE];
    for at in 0..15 {
        // Its references: surfaces 0, 1, 2 and so on, all used by this picture.
        picture[28 * (at + 1)] = at as u8;
        picture[28 * (at + 1) + 8] = PICTURE_HEVC_RPS_ST_CURR_BEFORE as u8;
    }
    // 640 x 480 in blocks of 64, 4:2:0.
    picture[448..452].copy_from_slice(&[0x80, 0x02, 0xe0, 0x01]);
    picture[452] = 1;
    picture[462] = 3;
    let picture = damaged(picture, &mut from);
    let mut slice = vec![0; SLICE];
    slice[0] = 64;
    let parameters = damaged(slice, &mut from);
    let data = damaged(vec![0; 64], &mut from).into_iter().chain(from.iter().copied()).collect();
    let sent = Sent { picture, matrix: Some(vec![16; 1016]), slices: vec![Slice { parameters, data }] };
    let film = Film { profile: PROFILE_HEVC_MAIN, width: 640, height: 480, depth: 8 };
    let pictures = (0..3).map(|surface| (surface, sent.clone())).collect();
    let _ = Recording { film, pictures }.play(&mut Hevc::default(), &decoder(&CONTROLS, 16));
});
