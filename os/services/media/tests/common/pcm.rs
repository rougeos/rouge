//! Our own H.264 encoder of one kind: every block is I_PCM, the samples as
//! they are. So a picture decoded must be the pattern that went in, bit for
//! bit, at any size, with no file of anybody's.
#![allow(dead_code)]

#[derive(Default)]
struct Bits {
    bytes: Vec<u8>,
    used: u32,
}

impl Bits {
    fn bit(&mut self, b: u32) {
        if self.used == 0 {
            self.bytes.push(0);
        }
        let last = self.bytes.last_mut().unwrap();
        *last |= (b as u8) << (7 - self.used);
        self.used = (self.used + 1) % 8;
    }
    fn bits(&mut self, value: u32, count: u32) {
        (0..count).rev().for_each(|i| self.bit(value >> i & 1));
    }
    fn ue(&mut self, value: u32) {
        let v = value + 1;
        let length = 32 - v.leading_zeros();
        self.bits(0, length - 1);
        self.bits(v, length);
    }
    fn align(&mut self) {
        while self.used != 0 {
            self.bit(0);
        }
    }
    fn trailing(mut self) -> Vec<u8> {
        self.bit(1);
        self.align();
        self.bytes
    }
}

/// A NAL unit: its header byte, then the bytes with emulation prevented.
fn nal(header: u8, payload: &[u8]) -> Vec<u8> {
    let mut out = vec![header];
    let mut zeros = 0;
    for &b in payload {
        if zeros >= 2 && b <= 3 {
            out.push(3);
            zeros = 0;
        }
        zeros = if b == 0 { zeros + 1 } else { 0 };
        out.push(b);
    }
    out
}

pub fn sps(width: u32, height: u32) -> Vec<u8> {
    let (mbs_w, mbs_h) = ((width + 15) / 16, (height + 15) / 16);
    let mut b = Bits::default();
    b.bits(66, 8); // baseline
    b.bits(0, 8);
    b.bits(52, 8); // level
    b.ue(0); // id
    b.ue(0); // frame_num of 4 bits
    b.ue(2); // order is the decoding order
    b.ue(1); // reference frames
    b.bit(0);
    b.ue(mbs_w - 1);
    b.ue(mbs_h - 1);
    b.bit(1); // frames only
    b.bit(1);
    let (right, bottom) = (mbs_w * 16 - width, mbs_h * 16 - height);
    b.bit(u32::from(right + bottom > 0));
    if right + bottom > 0 {
        b.ue(0);
        b.ue(right / 2);
        b.ue(0);
        b.ue(bottom / 2);
    }
    b.bit(1); // VUI: the colours said
    b.bit(0); // no aspect ratio
    b.bit(0); // no overscan
    b.bit(1); // video signal type
    b.bits(5, 3);
    b.bit(0); // limited range
    b.bit(1); // colour description
    b.bits(1, 8); // primaries BT.709
    b.bits(13, 8); // transfer sRGB
    b.bits(6, 8); // matrix BT.601
    b.bit(0); // chroma place
    b.bit(0); // timing
    b.bit(0);
    b.bit(0); // hrd
    b.bit(0); // picture structure
    b.bit(0); // restriction
    nal(0x67, &b.trailing())
}

pub fn pps() -> Vec<u8> {
    let mut b = Bits::default();
    b.ue(0);
    b.ue(0);
    b.bit(0); // CAVLC
    b.bit(0);
    b.ue(0);
    b.ue(0);
    b.ue(0);
    b.bit(0);
    b.bits(0, 2);
    b.ue(0); // qp 26
    b.ue(0);
    b.ue(0);
    b.bit(1); // deblocking control
    b.bit(0);
    b.bit(0);
    nal(0x68, &b.trailing())
}

/// The sample of plane 0, 1 or 2 at (x, y) of picture `n`.
pub fn sample(plane: usize, x: u32, y: u32, n: u32) -> u8 {
    (x.wrapping_mul(7) ^ y.wrapping_mul(13)).wrapping_add(n.wrapping_mul(31)).wrapping_add(plane as u32 * 91) as u8
}

/// What picture `n` must decode to.
pub fn picture(width: u32, height: u32, n: u32) -> Vec<u8> {
    let mut out = Vec::new();
    for plane in 0..3 {
        let (w, h) = if plane == 0 { (width, height) } else { ((width + 1) / 2, (height + 1) / 2) };
        for y in 0..h {
            (0..w).for_each(|x| out.push(sample(plane, x, y, n)));
        }
    }
    out
}

pub fn idr(width: u32, height: u32, n: u32) -> Vec<u8> {
    let (mbs_w, mbs_h) = ((width + 15) / 16, (height + 15) / 16);
    let mut b = Bits::default();
    b.ue(0); // first block
    b.ue(7); // I, every slice
    b.ue(0);
    b.bits(0, 4); // frame_num
    b.ue(n % 2); // idr_pic_id
    b.bit(0);
    b.bit(0);
    b.ue(0); // qp delta
    b.ue(1); // no deblocking
    for my in 0..mbs_h {
        for mx in 0..mbs_w {
            b.ue(25); // I_PCM
            b.align();
            for plane in 0..3 {
                let side = if plane == 0 { 16 } else { 8 };
                for y in 0..side {
                    for x in 0..side {
                        b.bits(u32::from(sample(plane, mx * side + x, my * side + y, n)), 8);
                    }
                }
            }
        }
    }
    nal(0x65, &b.trailing())
}

pub fn annex_b(units: &[Vec<u8>]) -> Vec<u8> {
    units.iter().flat_map(|u| [0, 0, 0, 1].into_iter().chain(u.iter().copied())).collect()
}

/// A packet on its own: parameters and one picture, Annex B.
pub fn packet(width: u32, height: u32, n: u32) -> Vec<u8> {
    annex_b(&[sps(width, height), pps(), idr(width, height, n)])
}

/// The `avcC` of these sizes, and a packet of it (lengths of 4 bytes).
pub fn avcc(width: u32, height: u32) -> Vec<u8> {
    let (s, p) = (sps(width, height), pps());
    let mut out = vec![1, s[1], s[2], s[3], 0xff, 0xe1];
    out.extend_from_slice(&(s.len() as u16).to_be_bytes());
    out.extend_from_slice(&s);
    out.push(1);
    out.extend_from_slice(&(p.len() as u16).to_be_bytes());
    out.extend_from_slice(&p);
    out
}

pub fn avcc_packet(width: u32, height: u32, n: u32) -> Vec<u8> {
    let slice = idr(width, height, n);
    let mut out = (slice.len() as u32).to_be_bytes().to_vec();
    out.extend_from_slice(&slice);
    out
}
