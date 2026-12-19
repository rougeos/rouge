//! The built-in pointer: a plain arrow drawn from a small bitmap, used for
//! every shape a client names (the image has no cursor theme; the real
//! cursor set is a later task). A client may still set its own cursor
//! surface, which is drawn instead.

use smithay::backend::{allocator::Fourcc, renderer::element::memory::MemoryRenderBuffer};
use smithay::utils::Transform;

/// `#` outline, `.` fill, anything else transparent. The hot spot is the
/// top-left pixel.
const ARROW: [&str; 19] = [
    "#           ",
    "##          ",
    "#.#         ",
    "#..#        ",
    "#...#       ",
    "#....#      ",
    "#.....#     ",
    "#......#    ",
    "#.......#   ",
    "#........#  ",
    "#.........# ",
    "#......#####",
    "#...#..#    ",
    "#..# #..#   ",
    "#.#  #..#   ",
    "##    #..#  ",
    "#     #..#  ",
    "       #..# ",
    "       ###  ",
];

/// The arrow at an integer scale, as a buffer the renderers can draw.
pub fn arrow(scale: i32) -> MemoryRenderBuffer {
    let scale = scale.max(1) as usize;
    let (w, h) = (ARROW[0].len(), ARROW.len());
    let (bw, bh) = (w * scale, h * scale);
    let mut px = vec![0u8; bw * bh * 4];
    for (y, row) in ARROW.iter().enumerate() {
        for (x, c) in row.bytes().enumerate() {
            // Argb8888 is B, G, R, A in memory (little endian), premultiplied.
            let v: [u8; 4] = match c {
                b'#' => [0, 0, 0, 255],
                b'.' => [255, 255, 255, 255],
                _ => continue,
            };
            for dy in 0..scale {
                for dx in 0..scale {
                    let i = ((y * scale + dy) * bw + x * scale + dx) * 4;
                    px[i..i + 4].copy_from_slice(&v);
                }
            }
        }
    }
    MemoryRenderBuffer::from_slice(&px, Fourcc::Argb8888, (bw as i32, bh as i32), scale as i32, Transform::Normal, None)
}
