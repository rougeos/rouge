//! A JPEG, with libjpeg-turbo: it can decode straight to a half, a quarter or an eighth of each
//! side, which the picture library cannot. The library takes the few this does not.

// Only the library needs the colors of video formats.
#[allow(dead_code)]
mod color;
mod passes;

use std::ffi::{c_char, c_int, c_void, CStr};

use picture_helper::answer::{Record, Status};
use picture_helper::confine::Allow;
use picture_helper::inside::{done, end, fail, file, pixels, room, Job};
use picture_helper::resample::{resample, upright, Window};

#[repr(C)]
struct Scale {
    over: c_int,
    under: c_int,
}

// turbojpeg.h, version 3.
#[link(name = "turbojpeg")]
extern "C" {
    fn tj3Init(what: c_int) -> *mut c_void;
    fn tj3Set(handle: *mut c_void, parameter: c_int, value: c_int) -> c_int;
    fn tj3Get(handle: *mut c_void, parameter: c_int) -> c_int;
    fn tj3DecompressHeader(handle: *mut c_void, file: *const u8, length: usize) -> c_int;
    fn tj3SetScalingFactor(handle: *mut c_void, scale: Scale) -> c_int;
    fn tj3Decompress8(handle: *mut c_void, file: *const u8, length: usize, out: *mut u8, stride: c_int, format: c_int) -> c_int;
    fn tj3GetErrorStr(handle: *mut c_void) -> *const c_char;
    fn tj3GetErrorCode(handle: *mut c_void) -> c_int;
}
const DECOMPRESS: c_int = 1;
const WIDTH: c_int = 5;
const HEIGHT: c_int = 6;
const PRECISION: c_int = 7;
const COLORS: c_int = 8;
const SCAN_LIMIT: c_int = 13;
const GRAY: c_int = 2;
const CMYK: c_int = 3;
const RGBA: c_int = 7;
const WARNING: c_int = 0;

fn main() {
    let job = Job::begin(Allow::Nothing);
    let file = file();
    let about = Markers::read(file);
    unsafe {
        let jpeg = tj3Init(DECOMPRESS);
        let why = || CStr::from_ptr(tj3GetErrorStr(jpeg)).to_string_lossy();
        // A progressive JPEG can hold thousands of passes over nothing.
        tj3Set(jpeg, SCAN_LIMIT, passes::SCAN_LIMIT as c_int);
        let read = tj3DecompressHeader(jpeg, file.as_ptr(), file.len());
        if tj3Get(jpeg, WIDTH) <= 0 || read != 0 && tj3GetErrorCode(jpeg) != WARNING {
            fail(Status::Damaged, &why());
        }
        if tj3Get(jpeg, COLORS) >= CMYK || tj3Get(jpeg, PRECISION) != 8 {
            end(Record::error(Status::TryLibrary));
        }
        let (w, h) = (tj3Get(jpeg, WIDTH) as u32, tj3Get(jpeg, HEIGHT) as u32);
        let on_its_side = about.orientation >= 5;
        let (up_w, up_h) = turn(on_its_side, (w, h));
        let original = (up_w as f64, up_h as f64);
        let plan = job.plan(original.0, original.1, 1);

        // The smallest part of each side that still has a pixel for each of the answer's.
        let (out, shown) = (turn(on_its_side, plan.out), turn(on_its_side, plan.shown));
        let part = |side: u32, eighths: u32| (side * eighths).div_ceil(8);
        let has = |side: u32, e: u32, shown: f64| (part(side, e) as f64 * shown).round() as u32;
        let covers = |e: &u32| has(w, *e, shown.0) >= out.0 && has(h, *e, shown.1) >= out.1;
        let eighths = [1, 2, 4].into_iter().find(covers).unwrap_or(8);
        let (dw, dh) = (part(w, eighths), part(h, eighths));
        let mut decoded = room(dw as usize * dh as usize * 4);
        let scale = Scale { over: 1, under: 8 / eighths as c_int };
        if tj3SetScalingFactor(jpeg, scale) != 0 {
            fail(Status::Failed, &why());
        }
        // At an eighth, most of a progressive file is passes that change nothing.
        let shorter = if eighths == 1 { passes::for_an_eighth(file) } else { None };
        let data = shorter.as_deref().unwrap_or(file);
        if tj3Decompress8(jpeg, data.as_ptr(), data.len(), decoded.as_mut_ptr(), dw as c_int * 4, RGBA) != 0 {
            // Small faults leave a picture that every viewer shows. A file that is cut short is not one.
            let why = why();
            if tj3GetErrorCode(jpeg) != WARNING || why.contains("Premature end of JPEG file") {
                let memory = why.contains("nsufficient memory") || why.contains("Memory allocation");
                fail(if memory { Status::TooLarge } else { Status::Damaged }, &why);
            }
        }

        let window = Window::center((dw, dh), shown);
        let place = pixels(plan.out);
        if about.orientation == 1 {
            resample(&decoded, dw as usize * 4, (dw, dh), window, place, out);
        } else {
            let mut lying = room(place.len());
            resample(&decoded, dw as usize * 4, (dw, dh), window, &mut lying, out);
            upright(&lying, out.0, out.1, about.orientation, place);
        }
        if !about.profile.is_empty() {
            color::from_icc(&about.profile, tj3Get(jpeg, COLORS) == GRAY, place);
        }
        done(plan, original, 1);
    }
}

fn turn<T>(on_its_side: bool, (a, b): (T, T)) -> (T, T) {
    if on_its_side { (b, a) } else { (a, b) }
}

/// What the file says before its pixels: which way is up, and its color profile.
struct Markers {
    orientation: u8,
    profile: Vec<u8>,
}

impl Markers {
    fn read(file: &[u8]) -> Markers {
        let mut found = Markers { orientation: 1, profile: Vec::new() };
        let mut parts: Vec<(u8, &[u8])> = Vec::new();
        let mut i = 2;
        while let Some(&[0xff, marker, high, low]) = file.get(i..i + 4) {
            if marker == 0xff {
                i += 1; // Padding.
                continue;
            }
            let length = u16::from_be_bytes([high, low]) as usize;
            // The pixels begin, or this is no list of markers.
            if marker == 0xda || length < 2 {
                break;
            }
            let Some(body) = file.get(i + 4..i + 2 + length) else { break };
            if let (0xe1, Some(exif)) = (marker, body.strip_prefix(b"Exif\0\0")) {
                found.orientation = orientation(exif).unwrap_or(found.orientation);
            }
            if let (0xe2, Some([number, _, part @ ..])) = (marker, body.strip_prefix(b"ICC_PROFILE\0")) {
                parts.push((*number, part));
            }
            i += 2 + length;
        }
        parts.sort_by_key(|p| p.0);
        found.profile = parts.iter().flat_map(|p| p.1).copied().collect();
        found
    }
}

/// The orientation in the first folder of a camera's notes, which have a TIFF's form.
fn orientation(exif: &[u8]) -> Option<u8> {
    let little = exif.starts_with(b"II");
    let two = |at: usize| {
        let b = exif.get(at..at.checked_add(2)?)?.try_into().ok()?;
        Some(if little { u16::from_le_bytes(b) } else { u16::from_be_bytes(b) } as usize)
    };
    let four = |at: usize| Some(if little { two(at)? | two(at + 2)? << 16 } else { two(at)? << 16 | two(at + 2)? });
    let folder = four(4)?;
    let entry = (0..two(folder)?).map(|n| folder + 2 + n * 12).find(|e| two(*e) == Some(0x0112))?;
    two(entry + 8).filter(|o| (1..=8).contains(o)).map(|o| o as u8)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn exif(big: bool, value: u8) -> Vec<u8> {
        match big {
            true => [b"MM\0*\0\0\0\x08\0\x02".as_slice(), &[0; 12], &[1, 0x12, 0, 3, 0, 0, 0, 1, 0, value, 0, 0]].concat(),
            false => [b"II*\0\x08\0\0\0\x01\0".as_slice(), &[0x12, 1, 3, 0, 1, 0, 0, 0, value, 0, 0, 0]].concat(),
        }
    }

    fn marker(kind: u8, body: &[u8]) -> Vec<u8> {
        [&[0xff, kind], (body.len() as u16 + 2).to_be_bytes().as_slice(), body].concat()
    }

    #[test]
    fn orientation_in_both_byte_orders() {
        assert_eq!(orientation(&exif(true, 6)), Some(6));
        assert_eq!(orientation(&exif(false, 8)), Some(8));
        assert_eq!(orientation(&exif(false, 9)), None);
        assert_eq!(orientation(b"II*\0\xff\xff\xff\xff"), None);
        assert_eq!(orientation(b""), None);
    }

    #[test]
    fn markers_before_the_pixels() {
        let file = [
            b"\xff\xd8".to_vec(),
            marker(0xe2, b"ICC_PROFILE\0\x02\x02world"),
            marker(0xe1, &[b"Exif\0\0".as_slice(), &exif(true, 3)].concat()),
            vec![0xff],
            marker(0xe1, &[b"Exif\0\0".as_slice(), &exif(true, 0)].concat()),
            marker(0xe2, b"ICC_PROFILE\0\x01\x02hello "),
            marker(0xda, b"......"),
            marker(0xe1, &[b"Exif\0\0".as_slice(), &exif(true, 5)].concat()),
        ]
        .concat();
        let m = Markers::read(&file);
        assert_eq!((m.orientation, m.profile.as_slice()), (3, b"hello world".as_slice()));
        for cut in 0..file.len() {
            Markers::read(&file[..cut]);
        }
    }
}
