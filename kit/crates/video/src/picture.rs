//! What the system's decoder gives, as the player's sinks take it: pictures as NV12 in GStreamer's own
//! layout, and the order of the channels of sound.

/// The sizes of an NV12 picture as GStreamer lays it out: rows of a multiple of four bytes, an even
/// number of luma rows.
fn layout(width: usize, height: usize) -> (usize, usize) {
    (width.next_multiple_of(4), height.next_multiple_of(2))
}

/// The NV12 picture of three planes of 4:2:0, of 8 bits, or of 10 bits in the low bits of 16, which are
/// cut to 8. Each plane holds its rows `strides` bytes apart, the last one to its end at least.
pub fn nv12(planes: [&[u8]; 3], strides: [usize; 3], width: usize, height: usize, is_ten_bits: bool) -> Vec<u8> {
    let (stride, rows) = layout(width, height);
    let sample = if is_ten_bits { 2 } else { 1 };
    let (half_width, half_height) = (width.div_ceil(2), height.div_ceil(2));
    let mut out = vec![0; stride * rows * 3 / 2];
    let (luma, chroma) = out.split_at_mut(stride * rows);
    let eight = |pair: &[u8; 2]| (u16::from_le_bytes(*pair) >> 2).min(255) as u8;
    for (y, row) in luma.chunks_exact_mut(stride).take(height).enumerate() {
        let from = &planes[0][y * strides[0]..][..width * sample];
        if is_ten_bits {
            row.iter_mut().zip(from.as_chunks::<2>().0).for_each(|(to, from)| *to = eight(from));
        } else {
            row[..width].copy_from_slice(from);
        }
    }
    for (y, row) in chroma.chunks_exact_mut(stride).take(half_height).enumerate() {
        let blue = &planes[1][y * strides[1]..][..half_width * sample];
        let red = &planes[2][y * strides[2]..][..half_width * sample];
        let pairs = row.as_chunks_mut::<2>().0.iter_mut();
        if is_ten_bits {
            for ((to, blue), red) in pairs.zip(blue.as_chunks::<2>().0).zip(red.as_chunks::<2>().0) {
                *to = [eight(blue), eight(red)];
            }
        } else {
            for ((to, blue), red) in pairs.zip(blue).zip(red) {
                *to = [*blue, *red];
            }
        }
    }
    out
}

/// GStreamer's channel position for each of WAVE's, by the bit of WAVE's mask.
const POSITIONS: [u8; 18] = [0, 1, 2, 3, 4, 5, 6, 7, 8, 10, 11, 15, 12, 14, 13, 16, 20, 17];

/// The channels of sound whose layout is WAVE's `mask`, as GStreamer takes them: its `channel-mask`, and
/// for each channel that it takes, which of the given ones it is. No mask when the layout is not known,
/// or says another number of channels.
pub fn channels(mask: u64, count: usize) -> (Option<u64>, Vec<usize>) {
    let positions: Vec<u8> = (0..POSITIONS.len()).filter(|bit| mask >> bit & 1 != 0).map(|bit| POSITIONS[bit]).collect();
    let mut order: Vec<usize> = (0..count).collect();
    if mask >> POSITIONS.len() != 0 || positions.len() != count {
        return (None, order);
    }
    order.sort_by_key(|&channel| positions[channel]);
    (Some(positions.iter().fold(0, |all, position| all | 1 << position)), order)
}

/// The samples (`f32`, interleaved) with their channels in `order`.
pub fn reorder(samples: Vec<u8>, order: &[usize]) -> Vec<u8> {
    if order.iter().enumerate().all(|(to, from)| to == *from) {
        return samples;
    }
    let mut out = Vec::with_capacity(samples.len());
    for frame in samples.chunks_exact(order.len() * 4) {
        order.iter().for_each(|&from| out.extend_from_slice(&frame[from * 4..from * 4 + 4]));
    }
    out
}

/// The shape of one pixel as the decoder says it, in small whole numbers. None where it says none (0 and
/// 0), or one that no picture has: past sixteen to one, or numbers that no sizes can be made with.
pub fn shape(wide: u32, high: u32) -> Option<(u32, u32)> {
    let (mut a, mut b) = (wide, high);
    while b != 0 {
        (a, b) = (b, a % b);
    }
    if wide == 0 || high == 0 {
        return None;
    }
    let (wide, high) = (wide / a, high / a);
    (wide.max(high) <= 65_535 && wide.max(high) / wide.min(high) < 16).then_some((wide, high))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn planes_become_nv12_with_their_rows_and_their_pairs() {
        // 3 by 3: odd sides, rows with room after them.
        let y = [1, 2, 3, 0, 0, 4, 5, 6, 0, 0, 7, 8, 9];
        let u = [10, 11, 0, 12, 13];
        let v = [20, 21, 0, 22, 23];
        let out = nv12([&y, &u, &v], [5, 3, 3], 3, 3, false);
        assert_eq!(out, [1, 2, 3, 0, 4, 5, 6, 0, 7, 8, 9, 0, 0, 0, 0, 0, 10, 20, 11, 21, 12, 22, 13, 23]);
    }

    #[test]
    fn ten_bits_are_cut_to_eight() {
        let words = |values: &[u16]| values.iter().flat_map(|v| v.to_le_bytes()).collect::<Vec<u8>>();
        let (y, u, v) = (words(&[0, 1023, 514, 3]), words(&[512]), words(&[700]));
        let out = nv12([&y, &u, &v], [4, 2, 2], 2, 2, true);
        assert_eq!(out, [0, 255, 0, 0, 128, 0, 0, 0, 128, 175, 0, 0]);
    }

    #[test]
    fn the_channels_are_in_gstreamers_order() {
        // 5.1 is in the same order by both.
        assert_eq!(channels(0x3f, 6), (Some(0x3f), vec![0, 1, 2, 3, 4, 5]));
        // Side left and right (bits 9 and 10) are GStreamer's 10 and 11.
        assert_eq!(channels(0x60f, 6), (Some(0xc0f), vec![0, 1, 2, 3, 4, 5]));
        // Top centre (bit 11, GStreamer's 15) comes after top front left (bit 12, GStreamer's 12).
        assert_eq!(channels(0x1803, 4), (Some(0x9003), vec![0, 1, 3, 2]));
        assert_eq!(channels(0, 2), (None, vec![0, 1]));
        assert_eq!(channels(0x3, 6).0, None);
        let samples: Vec<u8> = [1.0f32, 2.0, 3.0, 4.0].iter().flat_map(|s| s.to_le_bytes()).collect();
        let want: Vec<u8> = [2.0f32, 1.0, 4.0, 3.0].iter().flat_map(|s| s.to_le_bytes()).collect();
        assert_eq!(reorder(samples, &[1, 0]), want);
    }

    /// The cost of a picture's copy, printed: `cargo test --release -p kit-video nv12_cost -- --ignored --nocapture`.
    #[test]
    #[ignore]
    fn nv12_cost() {
        for (width, height) in [(1920usize, 1080usize), (3840, 2160)] {
            for is_ten_bits in [false, true] {
                let sample = if is_ten_bits { 2 } else { 1 };
                let y = vec![100u8; width * height * sample];
                let c = vec![50u8; width / 2 * height / 2 * sample];
                let strides = [width * sample, width / 2 * sample, width / 2 * sample];
                let mut times: Vec<f64> = (0..200)
                    .map(|_| {
                        let start = std::time::Instant::now();
                        std::hint::black_box(nv12([&y, &c, &c], strides, width, height, is_ten_bits));
                        start.elapsed().as_secs_f64() * 1e3
                    })
                    .collect();
                times.sort_by(f64::total_cmp);
                println!("nv12 {width}x{height} {} bits: median {:.2} ms, 95th {:.2} ms", if is_ten_bits { 10 } else { 8 }, times[100], times[190]);
            }
        }
    }

    #[test]
    fn a_pixel_has_a_shape_or_none() {
        assert_eq!([shape(1, 1), shape(80, 66), shape(4294967294, 4294967294)], [Some((1, 1)), Some((40, 33)), Some((1, 1))]);
        assert_eq!([shape(0, 0), shape(1, 0), shape(0, 1), shape(u32::MAX, 1), shape(1, 4_000_000), shape(65_537, 65_536)], [None; 6]);
    }
}
