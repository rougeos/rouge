//! A small film that translates whole (fuzz/start/hevc.rs), with bytes changed by the fuzzer.
#![no_main]
use video_translator::border::kernel_abi::*;
use video_translator::formats::hevc::Hevc;
use video_translator::recording::{changed, decoder};

#[path = "../start/hevc.rs"]
mod start;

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

libfuzzer_sys::fuzz_target!(|bytes: &[u8]| {
    let Some(film) = changed(&start::recording(), bytes) else { return };
    // Whole pictures, and slice by slice.
    for entries in [600, 1] {
        let _ = film.play(&mut Hevc::default(), &decoder(&CONTROLS, entries));
    }
});
