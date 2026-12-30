use std::ffi::{c_int, c_void};

use super::*;
use crate::{tj3Decompress8, tj3DecompressHeader, tj3Init, tj3Set, tj3SetScalingFactor, Scale};

// turbojpeg.h, version 3: the tests make their files and read them back with the library itself.
#[link(name = "turbojpeg")]
extern "C" {
    fn tj3Destroy(handle: *mut c_void);
    fn tj3Free(buffer: *mut c_void);
    fn tj3Compress8(
        handle: *mut c_void,
        pixels: *const u8,
        width: c_int,
        pitch: c_int,
        height: c_int,
        format: c_int,
        file: *mut *mut u8,
        length: *mut usize,
    ) -> c_int;
}
const QUALITY: c_int = 3;
const SUBSAMPLING: c_int = 4;
const PROGRESSIVE: c_int = 12;
const RESTART_BLOCKS: c_int = 18;
const S444: c_int = 0;
const S422: c_int = 1;
const S420: c_int = 2;
const GRAY: c_int = 3;
const S440: c_int = 4;
const S411: c_int = 5;
const RGBA: c_int = 7;

/// A JPEG of noise over slopes, so that every pass of it holds something.
fn made(width: usize, height: usize, sampling: c_int, progressive: bool, restart: c_int) -> Vec<u8> {
    let mut seed = 907u32;
    let pixels: Vec<u8> = (0..width * height * 4)
        .map(|n| {
            seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
            ((n / 4 % width + n / 4 / width + n % 4 * 70) as u8).wrapping_add((seed >> 26) as u8)
        })
        .collect();
    unsafe {
        let jpeg = tj3Init(0);
        for (parameter, value) in
            [(QUALITY, 90), (SUBSAMPLING, sampling), (PROGRESSIVE, progressive as c_int), (RESTART_BLOCKS, restart)]
        {
            assert_eq!(tj3Set(jpeg, parameter, value), 0);
        }
        let (mut file, mut length) = (std::ptr::null_mut(), 0);
        let (w, h) = (width as c_int, height as c_int);
        assert_eq!(tj3Compress8(jpeg, pixels.as_ptr(), w, 0, h, RGBA, &mut file, &mut length), 0);
        let made = std::slice::from_raw_parts(file, length).to_vec();
        tj3Free(file.cast());
        tj3Destroy(jpeg);
        made
    }
}

/// The pixels at an eighth, and whether the library had anything to say.
fn eighth(file: &[u8], width: usize, height: usize) -> (c_int, Vec<u8>) {
    let (w, h) = (width.div_ceil(8), height.div_ceil(8));
    let mut out = vec![0; w * h * 4];
    unsafe {
        let jpeg = tj3Init(1);
        assert_eq!(tj3DecompressHeader(jpeg, file.as_ptr(), file.len()), 0);
        assert_eq!(tj3SetScalingFactor(jpeg, Scale { over: 1, under: 8 }), 0);
        let said = tj3Decompress8(jpeg, file.as_ptr(), file.len(), out.as_mut_ptr(), w as c_int * 4, RGBA);
        tj3Destroy(jpeg);
        (said, out)
    }
}

fn same_at_an_eighth(width: usize, height: usize, sampling: c_int, restart: c_int) {
    let file = made(width, height, sampling, true, restart);
    let short = for_an_eighth(&file).expect("a file from the library is understood");
    assert!(short.len() < file.len(), "{} of {} bytes", short.len(), file.len());
    let (said, pixels) = eighth(&short, width, height);
    assert_eq!(said, 0, "a warning for {width}x{height}, sampling {sampling}, restart {restart}");
    assert!(
        pixels == eighth(&file, width, height).1,
        "other pixels for {width}x{height}, sampling {sampling}, restart {restart}"
    );
}

#[test]
fn the_same_pixels_from_fewer_passes() {
    for sampling in [S444, S422, S420, GRAY, S440, S411] {
        for (width, height) in [(640, 480), (333, 251), (8, 8), (1, 1)] {
            same_at_an_eighth(width, height, sampling, 0);
        }
    }
}

#[test]
fn restart_markers() {
    for sampling in [S444, S420] {
        for restart in [1, 7] {
            same_at_an_eighth(333, 251, sampling, restart);
        }
    }
}

#[test]
fn more_blocks_than_one_symbol_covers() {
    // 65536 blocks: three symbols, whose bytes include 0xff.
    same_at_an_eighth(2048, 2048, S444, 0);
}

#[test]
fn a_usual_file_is_untouched() {
    for sampling in [S444, S420, GRAY] {
        assert_eq!(for_an_eighth(&made(64, 48, sampling, false, 0)), None);
    }
}

/// Where each marker of a file begins, those inside a pass's data included.
fn markers(file: &[u8]) -> Vec<usize> {
    (0..file.len() - 1).filter(|&at| file[at] == 0xff && !matches!(file[at + 1], 0x00 | 0xff)).collect()
}

#[test]
fn a_file_cut_short_is_untouched() {
    for restart in [0, 2] {
        let file = made(96, 64, S420, true, restart);
        assert!(for_an_eighth(&file).is_some());
        let at = markers(&file);
        assert!(at.len() > 10);
        for cut in at.iter().flat_map(|&at| [at, at + 1, at + 2, at + 3, at + 5]).chain((0..file.len()).step_by(7)) {
            if cut < file.len() {
                assert_eq!(for_an_eighth(&file[..cut]), None, "cut at {cut} of {}", file.len());
            }
        }
        // With an end marker put after the cut. Where passes are then missing, the file is left as
        // it is. Where only the data of the last ones is short, the pixels are still the same.
        let mut left = 0;
        for &cut in &at[..at.len() - 1] {
            let ended = [&file[..cut], &[0xff, EOI]].concat();
            match for_an_eighth(&ended) {
                None => left += 1,
                Some(short) => assert!(eighth(&short, 96, 64).1 == eighth(&ended, 96, 64).1, "ended at {cut}"),
            }
        }
        assert!(left > 10);
    }
}

#[test]
fn what_follows_the_end_marker_is_left_off() {
    let file = made(96, 64, S420, true, 0);
    let longer = [file.as_slice(), b"a film behind the photo"].concat();
    assert_eq!(for_an_eighth(&longer), for_an_eighth(&file));
}

#[test]
fn something_not_understood_is_untouched() {
    let file = made(96, 64, S420, true, 0);
    let end = file.len() - 2;
    for extra in [&[0xff, 0xdc, 0, 4, 0, 64][..], &[0xff, 0xc0, 0, 2], &[0xff, 0xff], &[0xff, 0xfe, 0, 1]] {
        assert_eq!(for_an_eighth(&[&file[..end], extra, &file[end..]].concat()), None, "{extra:?}");
    }
}

/// A pass's part, first and last value, and bits.
type Pass = (u8, u8, u8, u8);

/// A file of passes with no data worth decoding: three parts, then `scans` as (part, from, to, bits).
fn written(scans: &[Pass]) -> Vec<u8> {
    let mut file = vec![0xff, 0xd8, 0xff, SOF2, 0, 17, 8, 0, 16, 0, 16, 3, 1, 0x22, 0, 2, 0x11, 0, 3, 0x11, 0];
    for &(part, from, to, bits) in scans {
        file.extend_from_slice(&[0xff, SOS, 0, 8, 1, part, 0, from, to, bits, 0x55]);
    }
    file.extend_from_slice(&[0xff, EOI]);
    file
}

fn whole() -> Vec<Pass> {
    vec![(1, 0, 0, 0), (2, 0, 0, 0), (3, 0, 0, 0), (1, 1, 63, 0), (2, 1, 63, 0), (3, 1, 63, 0)]
}

#[test]
fn passes_out_of_order_are_untouched() {
    assert!(for_an_eighth(&written(&whole())).is_some());
    let changed = |change: &dyn Fn(&mut Vec<Pass>)| {
        let mut scans = whole();
        change(&mut scans);
        assert_eq!(for_an_eighth(&written(&scans)), None, "{scans:?}");
    };
    // Other values before the first, a pass twice, a bit that skips one, a finer pass before the
    // first, a part that is not in the frame, two parts in a pass of other values, a range turned
    // round, one past the block, and a value never sent in full.
    changed(&|s| s.swap(0, 3));
    changed(&|s| s.push((1, 1, 63, 0)));
    changed(&|s| (s[3].3, _) = (0x02, s.push((1, 1, 63, 0x10))));
    changed(&|s| s.insert(3, (1, 1, 63, 0x10)));
    changed(&|s| s.push((9, 0, 0, 0)));
    changed(&|s| s[3] = (1, 0, 63, 0));
    changed(&|s| s[3] = (1, 5, 4, 0));
    changed(&|s| s[3] = (1, 1, 64, 0));
    changed(&|s| s[3].3 = 0x01);
    changed(&|s| s.truncate(5));
}

#[test]
fn thousands_of_passes_are_untouched() {
    // Each value in a pass of its own, from its 13th bit down: all in order, 2 700 passes.
    let mut scans: Vec<Pass> = Vec::new();
    for value in 0..64 {
        for part in 1..=3 {
            scans.push((part, value, value, 13));
            scans.extend((0..13).rev().map(|low| (part, value, value, (low + 1) << 4 | low)));
        }
    }
    assert!(scans.len() > 2000);
    assert_eq!(for_an_eighth(&written(&scans)), None);
    // Not so many, and still more than the decoder takes: each value sent in three passes.
    let mut many = vec![(1, 0, 0, 0), (2, 0, 0, 0), (3, 0, 0, 0)];
    for value in 1..=63 {
        for part in 1..=3 {
            many.push((part, value, value, 2));
            many.extend([(part, value, value, 0x21), (part, value, value, 0x10)]);
        }
    }
    assert!(many.len() > SCAN_LIMIT);
    assert_eq!(for_an_eighth(&written(&many)), None);
}
