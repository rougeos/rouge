//! From the picture's own colors to sRGB, with LittleCMS.

use std::ffi::c_void;

#[repr(C)]
struct Xyy(f64, f64, f64);

#[link(name = "lcms2")]
extern "C" {
    fn cmsOpenProfileFromMem(bytes: *const c_void, length: u32) -> *mut c_void;
    fn cmsGetColorSpace(profile: *mut c_void) -> u32;
    fn cmsCreate_sRGBProfile() -> *mut c_void;
    fn cmsBuildTabulatedToneCurve16(context: *mut c_void, count: u32, values: *const u16) -> *mut c_void;
    fn cmsCreateRGBProfile(white: *const Xyy, primaries: *const [Xyy; 3], curves: *const [*mut c_void; 3]) -> *mut c_void;
    fn cmsCreateTransform(from: *mut c_void, from_format: u32, to: *mut c_void, to_format: u32, intent: u32, flags: u32) -> *mut c_void;
    fn cmsDoTransform(transform: *mut c_void, from: *const c_void, to: *mut c_void, count: u32);
}

const RGB: u32 = u32::from_be_bytes(*b"RGB ");
const GRAY: u32 = u32::from_be_bytes(*b"GRAY");
/// Red, green, blue and one byte that is left as it is.
const RGBA_8: u32 = 4 << 16 | 1 << 7 | 3 << 3 | 1;
/// One byte of gray and three that are not looked at.
const GRAY_8: u32 = 3 << 16 | 3 << 7 | 1 << 3 | 1;
const PERCEPTUAL: u32 = 0;

/// Changes `pixels` (red, green, blue, alpha) from the colors of `profile`, or leaves them when it
/// is no profile for them. `are_gray`: the picture is, so a profile for gray is right too.
fn change(profile: *mut c_void, are_gray: bool, pixels: &mut [u8]) {
    unsafe {
        let from = match if profile.is_null() { 0 } else { cmsGetColorSpace(profile) } {
            RGB => RGBA_8,
            GRAY if are_gray => GRAY_8,
            _ => return,
        };
        let transform = cmsCreateTransform(profile, from, cmsCreate_sRGBProfile(), RGBA_8, PERCEPTUAL, 0);
        if !transform.is_null() {
            let place: *mut c_void = pixels.as_mut_ptr().cast();
            cmsDoTransform(transform, place, place, (pixels.len() / 4) as u32);
        }
    }
}

/// From the ICC profile a picture carries.
pub fn from_icc(profile: &[u8], are_gray: bool, pixels: &mut [u8]) {
    change(unsafe { cmsOpenProfileFromMem(profile.as_ptr().cast(), profile.len() as u32) }, are_gray, pixels);
}

/// From the color numbers of a video format (ITU-T H.273), as an AVIF or a PNG can carry them.
pub fn from_numbers(primaries: u8, transfer: u8, pixels: &mut [u8]) {
    // 1 is sRGB's own primaries, and 1, 6, 13, 14 and 15 are curves shown as sRGB's.
    let primaries = match primaries {
        9 => [(0.708, 0.292), (0.170, 0.797), (0.131, 0.046)],
        11 | 12 => [(0.680, 0.320), (0.265, 0.690), (0.150, 0.060)],
        _ => [(0.640, 0.330), (0.300, 0.600), (0.150, 0.060)],
    };
    let is_srgb = primaries[0].0 == 0.640;
    let light: fn(f64) -> f64 = match transfer {
        4 => |v| v.powf(2.2),
        5 => |v| v.powf(2.8),
        8 => |v| v,
        16 => |v| shown(pq(v)),
        18 => |v| shown(hlg(v)),
        _ if is_srgb => return,
        _ => |v| if v <= 0.04045 { v / 12.92 } else { ((v + 0.055) / 1.055).powf(2.4) },
    };
    let curve: Vec<u16> = (0..4096).map(|i| (light(i as f64 / 4095.0) * 65_535.0).round() as u16).collect();
    unsafe {
        let curve = cmsBuildTabulatedToneCurve16(std::ptr::null_mut(), curve.len() as u32, curve.as_ptr());
        let primaries = primaries.map(|(x, y)| Xyy(x, y, 1.0));
        change(cmsCreateRGBProfile(&Xyy(0.3127, 0.3290, 1.0), &primaries, &[curve; 3]), false, pixels);
    }
}

/// Light by the PQ curve, 1 being the white of a page (203 of its 10,000 candelas).
fn pq(v: f64) -> f64 {
    let p = v.powf(1.0 / 78.84375);
    ((p - 0.8359375).max(0.0) / (18.8515625 - 18.6875 * p)).powf(1.0 / 0.1593017578125) * 10_000.0 / 203.0
}

/// Light by the HLG curve, 1 being the white of a page (three quarters of the signal).
fn hlg(v: f64) -> f64 {
    let light = |v: f64| if v <= 0.5 { v * v / 3.0 } else { (((v - 0.55991073) / 0.17883277).exp() + 0.28466892) / 12.0 };
    light(v) / light(0.75)
}

/// Light above a page's white is pressed into the last quarter, so that it keeps some shape.
fn shown(light: f64) -> f64 {
    const KNEE: f64 = 0.75;
    if light <= KNEE {
        return light;
    }
    let over = (light - KNEE) / (1.0 - KNEE);
    KNEE + (1.0 - KNEE) * over / (1.0 + over)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn wide_colors_come_closer_and_gray_stays_gray() {
        let mut p = [200, 100, 50, 7, 128, 128, 128, 255];
        from_numbers(12, 13, &mut p);
        assert!(p[0] > 205 && p[2] < 45 && p[3] == 7, "{p:?}");
        assert!(p[4..7].iter().all(|c| c.abs_diff(128) <= 1) && p[7] == 255, "{p:?}");
        let mut q = [200, 100, 50, 7];
        from_numbers(1, 13, &mut q);
        assert_eq!(q, [200, 100, 50, 7]);
        from_icc(b"not a profile", true, &mut q);
        assert_eq!(q, [200, 100, 50, 7]);
    }

    #[test]
    fn a_gray_profile_is_applied() {
        // Gray whose numbers are light itself: a half of it is 188 in sRGB.
        let curve = [b"curv\0\0\0\0\0\0\0\x01\x01\0\0\0".as_slice()].concat();
        let white = b"XYZ \0\0\0\0\0\0\xf6\xd6\0\x01\0\0\0\0\xd3\x2d";
        let mut profile = vec![0; 128];
        profile[8..12].copy_from_slice(&[2, 0x10, 0, 0]);
        profile[12..24].copy_from_slice(b"mntrGRAYXYZ ");
        profile[36..40].copy_from_slice(b"acsp");
        profile[68..80].copy_from_slice(&white[8..]);
        profile.extend(2u32.to_be_bytes());
        for (name, at, length) in [(b"kTRC", 156u32, 16u32), (b"wtpt", 172, 20)] {
            profile.extend([name.as_slice(), &at.to_be_bytes(), &length.to_be_bytes()].concat());
        }
        profile.extend([&curve, white.as_slice()].concat());
        let length = profile.len() as u32;
        profile[..4].copy_from_slice(&length.to_be_bytes());
        let mut p = [128, 128, 128, 7, 0, 0, 0, 255, 255, 255, 255, 255];
        from_icc(&profile, false, &mut p);
        assert_eq!(p[..3], [128; 3]);
        from_icc(&profile, true, &mut p);
        assert!(p[..3].iter().all(|c| c.abs_diff(188) <= 1), "{p:?}");
        assert_eq!(p[3..], [7, 0, 0, 0, 255, 255, 255, 255, 255]);
    }

    #[test]
    fn bright_light_keeps_its_order() {
        for curve in [pq as fn(f64) -> f64, hlg] {
            let out: Vec<f64> = (0..=100).map(|i| shown(curve(i as f64 / 100.0))).collect();
            assert!(out.windows(2).all(|w| w[0] <= w[1]) && out[0] == 0.0 && out[100] <= 1.0 && out[100] > 0.9, "{out:?}");
        }
    }
}
