//! What a file says of its pictures, in GStreamer's words, as a frame's [`Form`] says it.

use kit_core::surface::{Matrix, Transfer, Turn, YuvColor};

/// From this many lines a file that names no matrix is taken as high definition (BT.709), below as BT.601.
const HIGH_DEFINITION: u32 = 720;

/// The colours of a picture of `height` lines, whose file names `colorimetry` (the field of its caps), or
/// nothing. What it does not name: BT.601 or BT.709 by the lines, and the limited range.
pub fn color(colorimetry: Option<&str>, height: u32) -> YuvColor {
    let by_height = if height < HIGH_DEFINITION { Matrix::Bt601 } else { Matrix::Bt709 };
    // A range, a matrix, a transfer function and primaries, by GStreamer's numbers; 0 for unknown.
    let numbers: [u32; 3] = match colorimetry.unwrap_or("") {
        "bt601" => [2, 4, 16],
        "bt709" => [2, 3, 5],
        "smpte240m" => [2, 5, 6],
        "bt2020" | "bt2020-10" => [2, 6, 13],
        "bt2100-pq" => [2, 6, 14],
        "bt2100-hlg" => [2, 6, 15],
        text => {
            let mut parts = text.split(':').map(|p| p.parse().unwrap_or(0));
            std::array::from_fn(|_| parts.next().unwrap_or(0))
        }
    };
    let [range, matrix, transfer] = numbers;
    YuvColor {
        matrix: match matrix {
            3 | 5 => Matrix::Bt709,
            4 => Matrix::Bt601,
            6 => Matrix::Bt2020,
            _ => by_height,
        },
        is_full_range: range == 1,
        transfer: match transfer {
            14 => Transfer::Pq,
            15 => Transfer::Hlg,
            _ => Transfer::Sdr,
        },
    }
}

/// The turn of an `image-orientation` tag (`rotate-90`, `flip-rotate-180`): clockwise, after the mirroring.
pub fn turn(orientation: &str) -> Option<Turn> {
    let (is_mirrored, degrees) = match orientation.strip_prefix("flip-") {
        Some(rest) => (true, rest),
        None => (false, orientation),
    };
    let quarters = match degrees {
        "rotate-0" => 0,
        "rotate-90" => 1,
        "rotate-180" => 2,
        "rotate-270" => 3,
        _ => return None,
    };
    Some(Turn { quarters, is_mirrored })
}

/// The fourcc and the modifier of a `drm-format` field (`NV12:0x0100000000000002`; linear without one).
pub fn drm_format(text: &str) -> Option<(u32, u64)> {
    let (name, modifier) = match text.split_once(':') {
        Some((name, modifier)) => (name, u64::from_str_radix(modifier.strip_prefix("0x")?, 16).ok()?),
        None => (text, 0),
    };
    // A fourcc shorter than four is padded with spaces (`R8  `).
    let mut code = [b' '; 4];
    if !(2..=4).contains(&name.len()) {
        return None;
    }
    code[..name.len()].copy_from_slice(name.as_bytes());
    Some((u32::from_le_bytes(code), modifier))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn colors_are_the_files_or_those_of_its_size() {
        let of = |text, height| {
            let c = color(text, height);
            (c.matrix, c.is_full_range)
        };
        assert_eq!(of(None, 719), (Matrix::Bt601, false));
        assert_eq!(of(None, 720), (Matrix::Bt709, false));
        assert_eq!(of(Some("bt709"), 240), (Matrix::Bt709, false));
        assert_eq!(of(Some("bt601"), 1080), (Matrix::Bt601, false));
        assert_eq!(of(Some("1:3:5:1"), 240), (Matrix::Bt709, true));
        assert_eq!(of(Some("1:4:0:0"), 1080), (Matrix::Bt601, true));
        // A range alone: the matrix is that of the size.
        assert_eq!(of(Some("1:0:0:0"), 720), (Matrix::Bt709, true));
        assert_eq!(color(Some("bt2100-pq"), 2160).transfer, Transfer::Pq);
        assert_eq!(color(Some("2:6:15:7"), 2160).transfer, Transfer::Hlg);
    }

    #[test]
    fn a_turn_is_read_from_its_tag() {
        assert_eq!(turn("rotate-90"), Some(Turn { quarters: 1, is_mirrored: false }));
        assert_eq!(turn("flip-rotate-270"), Some(Turn { quarters: 3, is_mirrored: true }));
        assert_eq!(turn("sideways"), None);
    }

    #[test]
    fn a_drm_format_is_a_fourcc_and_a_modifier() {
        assert_eq!(drm_format("NV12:0x0100000000000002"), Some((0x3231_564e, 0x0100_0000_0000_0002)));
        assert_eq!(drm_format("P010"), Some((0x3031_3050, 0)));
        assert_eq!(drm_format("NV12:linear"), None);
        assert_eq!(drm_format(""), None);
    }
}
