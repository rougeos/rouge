use crate::engine::*;

#[repr(C)]
struct G {
    _p: [u8; 0],
}

#[repr(C)]
struct GCell {
    cp: [u32; 16],
    ncp: u32,
    fg: [u8; 4],
    bg: [u8; 4],
    flags: u16,
    wide: u8,
    link: [u8; 256],
    nlink: usize,
}

unsafe extern "C" {
    fn gt_new(cols: usize, rows: usize, scrollback: usize) -> *mut G;
    fn gt_free(g: *mut G);
    fn gt_feed(g: *mut G, p: *const u8, n: usize);
    fn gt_replies(g: *mut G, n: *mut usize) -> *const u8;
    fn gt_clip(g: *mut G, n: *mut usize) -> *const u8;
    fn gt_resize(g: *mut G, cols: usize, rows: usize);
    fn gt_history(g: *mut G) -> usize;
    fn gt_cursor(g: *mut G, row: *mut usize, col: *mut usize);
    fn gt_cell(g: *mut G, line: std::ffi::c_long, col: usize, out: *mut GCell);
    fn gt_changed(g: *mut G, out: *mut u16, cap: usize, read: i32, cells: *mut usize) -> usize;
    fn gt_compress(g: *mut G);
    fn gt_modes(g: *mut G, out: *mut u8);
}

pub struct Ghostty(*mut G);

impl Drop for Ghostty {
    fn drop(&mut self) {
        unsafe { gt_free(self.0) }
    }
}

fn bytes(p: *const u8, n: usize) -> Vec<u8> {
    if n == 0 { Vec::new() } else { unsafe { std::slice::from_raw_parts(p, n) }.to_vec() }
}

fn color(c: [u8; 4]) -> Color {
    match c[0] {
        1 => Color::Indexed(c[1]),
        2 => Color::Rgb(c[1], c[2], c[3]),
        _ => Color::Default,
    }
}

impl Engine for Ghostty {
    const NAME: &'static str = "ghostty";
    fn new(cols: usize, rows: usize, scrollback: usize) -> Self {
        Ghostty(unsafe { gt_new(cols, rows, scrollback) })
    }
    fn feed(&mut self, b: &[u8]) {
        unsafe { gt_feed(self.0, b.as_ptr(), b.len()) }
    }
    fn take_replies(&mut self) -> Vec<u8> {
        let mut n = 0;
        let p = unsafe { gt_replies(self.0, &mut n) };
        bytes(p, n)
    }
    fn take_clipboard(&mut self) -> Vec<String> {
        let mut n = 0;
        let p = unsafe { gt_clip(self.0, &mut n) };
        bytes(p, n).split(|b| *b == 0).filter(|s| !s.is_empty()).map(|s| String::from_utf8_lossy(s).into_owned()).collect()
    }
    fn history(&mut self) -> usize {
        unsafe { gt_history(self.0) }
    }
    fn cursor(&mut self) -> (usize, usize) {
        let (mut r, mut c) = (0, 0);
        unsafe { gt_cursor(self.0, &mut r, &mut c) };
        (r, c)
    }
    fn cell(&mut self, line: isize, col: usize) -> Cell {
        let mut c: GCell = unsafe { std::mem::zeroed() };
        unsafe { gt_cell(self.0, line as _, col, &mut c) };
        let mut text: String = c.cp[..(c.ncp as usize).min(16)].iter().filter_map(|&u| char::from_u32(u)).collect();
        if c.wide == 2 || text == " " {
            text.clear();
        }
        let mut flags = 0;
        for (a, b) in [(1u16, BOLD), (2, ITALIC), (0x700, UNDERLINE), (16, INVERSE), (64, STRIKE)] {
            if c.flags & a != 0 {
                flags |= b;
            }
        }
        let link = (c.nlink > 0).then(|| String::from_utf8_lossy(&c.link[..c.nlink]).into_owned());
        Cell { text, fg: color(c.fg), bg: color(c.bg), flags, wide: c.wide, link }
    }
    fn changed(&mut self) -> Vec<usize> {
        let mut out = [0u16; 512];
        let mut cells = 0;
        let n = unsafe { gt_changed(self.0, out.as_mut_ptr(), out.len(), 0, &mut cells) };
        out[..n].iter().map(|&r| r as usize).collect()
    }
    fn frame(&mut self) -> usize {
        let mut out = [0u16; 512];
        let mut cells = 0;
        unsafe { gt_changed(self.0, out.as_mut_ptr(), out.len(), 1, &mut cells) };
        cells
    }
    fn resize(&mut self, cols: usize, rows: usize) {
        unsafe { gt_resize(self.0, cols, rows) }
    }
    fn compress(&mut self) -> bool {
        unsafe { gt_compress(self.0) };
        true
    }
    fn modes(&mut self) -> Modes {
        let mut o = [0u8; 4];
        unsafe { gt_modes(self.0, o.as_mut_ptr()) };
        Modes { bracketed_paste: o[0] != 0, mouse: o[1] != 0, mouse_sgr: o[2] != 0, kitty_flags: Some(o[3]) }
    }
}
