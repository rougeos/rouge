//! A small film that translates whole (fuzz/start/h264.rs), with bytes changed by the fuzzer.
#![no_main]
use video_translator::border::kernel_abi::*;
use video_translator::formats::{h264::H264, Ability};
use video_translator::recording::{changed, decoder};

#[path = "../start/h264.rs"]
mod start;

const CONTROLS: [u32; 8] = [
    H264_SPS,
    H264_PPS,
    H264_SLICE_PARAMS,
    H264_SCALING_MATRIX,
    H264_DECODE_PARAMS,
    H264_DECODE_MODE,
    H264_START_CODE,
    H264_PRED_WEIGHTS,
];

libfuzzer_sys::fuzz_target!(|bytes: &[u8]| {
    let Some(film) = changed(&start::recording(), bytes) else { return };
    // Whole pictures, and slice by slice.
    for mode in [DECODE_MODE_FRAME_BASED, DECODE_MODE_SLICE_BASED] {
        let mut abilities = decoder(&CONTROLS, 1);
        let only = Ability { choices: vec![mode], ..Default::default() };
        abilities.controls.insert(H264_DECODE_MODE, only);
        let _ = film.play(&mut H264::default(), &abilities);
    }
});
