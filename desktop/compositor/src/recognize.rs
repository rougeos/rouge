//! Pictures of our own cursors (T106, D218). A program that sends its
//! cursor as pixels from our cursor theme (desktop/cursor-theme: X11
//! programs, older toolkits) gets the vector cursor of that kind, drawn at
//! the output's scale, as if it had named the shape through cursor-shape.
//!
//! The theme's files are read once at start, from the folder the
//! compositor is given (`--cursor-theme DIR`); each frame is hashed (64-bit
//! SipHash, keyed at random for this process) and kept by its size in
//! pixels. A client's cursor is recognized when it is one surface with no
//! subsurfaces and a wl_shm ARGB8888 buffer of one of those sizes whose
//! pixels hash to a frame of that size; its size in points is the drawing's
//! box; and its hot spot is within a point of the frame's. Anything else is
//! drawn as the client sent it.
//!
//! What a client gains by sending these pixels on purpose: our cursor of
//! that kind, which it could have asked for by name (docs/cursors.md, and
//! the README's security notes). Nothing else is decided from the pixels.

use std::{
    cell::RefCell,
    collections::{HashMap, HashSet},
    hash::{BuildHasher, RandomState},
    path::Path,
};

use smithay::{
    backend::renderer::utils::{CommitCounter, with_renderer_surface_state},
    input::pointer::CursorImageSurfaceData,
    reexports::wayland_server::{Resource, protocol::wl_shm, protocol::wl_surface::WlSurface},
    utils::Transform,
    wayland::{
        compositor::{get_children, with_states},
        shm::with_buffer_contents,
    },
};

/// The environment variable that turns recognition off without a rebuild:
/// `ROUGE_CURSOR_RECOGNITION=off` in the compositor's environment, read at
/// start.
pub const SWITCH: &str = "ROUGE_CURSOR_RECOGNITION";

/// A theme file larger than this is not read.
const FILE_MAX: u64 = 4 << 20;
/// A frame wider or taller than this is not kept (the theme's largest is
/// 84x120); nor is a client's buffer of another size ever read.
const SIDE_MAX: u32 = 256;
/// At most this many images in a file.
const IMAGES_MAX: u32 = 1024;
const XCUR_IMAGE: u32 = 0xfffd_0002;

/// A frame of the theme: whose it is and its hot spot, in its pixels.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Frame {
    kind: &'static str,
    hot: (u32, u32),
}

/// What a surface's buffer was found to be at a commit: kept on the surface
/// so that its pixels are read once a commit.
type Seen = RefCell<Option<(CommitCounter, Option<(Frame, (u32, u32))>)>>;

/// The theme's frames, and the copy a client's buffer is read into.
pub struct Pictures {
    keys: RandomState,
    sizes: HashSet<(u32, u32)>,
    frames: HashMap<(u32, u32, u64), Frame>,
    /// As large as the largest frame, made once at start: a client's buffer
    /// is copied here (after its size is found among the theme's) and
    /// hashed from here.
    scratch: RefCell<Vec<u8>>,
}

impl Pictures {
    /// Nothing is recognized.
    pub fn off() -> Self {
        Pictures { keys: RandomState::new(), sizes: HashSet::new(), frames: HashMap::new(), scratch: RefCell::new(Vec::new()) }
    }

    /// The theme in `dir` (its `cursors/` folder), or nothing: no folder, no
    /// readable frame, or the switch set to `off`. Each case is said once in
    /// the log; a missing theme never stops the start.
    pub fn start(dir: Option<&Path>) -> Self {
        if std::env::var(SWITCH).as_deref() == Ok("off") {
            tracing::info!("cursor pictures: recognition is off ({SWITCH}=off): a client's cursor is drawn as sent");
            return Pictures::off();
        }
        let Some(dir) = dir else {
            tracing::info!("cursor pictures: no theme given (--cursor-theme): a client's cursor is drawn as sent");
            return Pictures::off();
        };
        if let Err(e) = std::fs::read_dir(dir.join("cursors")) {
            tracing::warn!("cursor pictures: {}: {e}: recognizes nothing, a client's cursor is drawn as sent", dir.join("cursors").display());
            return Pictures::off();
        }
        let p = Pictures::load(dir);
        if p.frames.is_empty() {
            tracing::warn!("cursor pictures: no frame read from {}: recognizes nothing, a client's cursor is drawn as sent", dir.display());
        } else {
            let kinds: HashSet<_> = p.frames.values().map(|f| f.kind).collect();
            tracing::info!("cursor pictures: {} frames of {} cursors from {}", p.frames.len(), kinds.len(), dir.display());
        }
        p
    }

    fn load(dir: &Path) -> Self {
        let mut p = Pictures::off();
        let mut largest = 0usize;
        for (kind, _) in crate::cursor::SET {
            let path = dir.join("cursors").join(kind);
            let data = match std::fs::metadata(&path) {
                Ok(m) if m.len() > FILE_MAX => {
                    tracing::warn!("cursor pictures: {} is over {FILE_MAX} bytes: not read", path.display());
                    continue;
                }
                Ok(_) => match std::fs::read(&path) {
                    Ok(d) => d,
                    Err(e) => {
                        tracing::warn!("cursor pictures: {}: {e}", path.display());
                        continue;
                    }
                },
                Err(e) => {
                    tracing::warn!("cursor pictures: {}: {e}", path.display());
                    continue;
                }
            };
            match images(&data) {
                Ok(list) => {
                    for (w, h, hot, px) in list {
                        largest = largest.max(px.len());
                        let key = (w, h, p.keys.hash_one(px));
                        let frame = Frame { kind, hot };
                        match p.frames.get(&key) {
                            Some(f) if f.kind != kind => tracing::warn!("cursor pictures: a {w}x{h} frame of {kind} is also one of {}: kept as {}", f.kind, f.kind),
                            Some(_) => {}
                            None => {
                                p.frames.insert(key, frame);
                                p.sizes.insert((w, h));
                            }
                        }
                    }
                }
                Err(e) => tracing::warn!("cursor pictures: {}: {e}", path.display()),
            }
        }
        p.scratch = RefCell::new(vec![0; largest]);
        p
    }

    /// The kind of ours that the client's cursor surface `s` shows, if it is
    /// a picture from the theme (the module's rules); None to draw it as
    /// sent. Its pixels are read once a commit.
    pub fn recognize(&self, s: &WlSurface) -> Option<&'static str> {
        if self.frames.is_empty() || !s.is_alive() || !get_children(s).is_empty() {
            return None;
        }
        let state = with_renderer_surface_state(s, |r| (r.current_commit(), r.buffer().cloned(), r.buffer_size(), r.view(), r.buffer_transform()))?;
        let (commit, Some(buffer), Some(size), Some(view), Transform::Normal) = state else { return None };
        let (seen, hotspot) = with_states(s, |st| {
            st.data_map.insert_if_missing(|| Seen::new(None));
            let seen = *st.data_map.get::<Seen>()?.borrow();
            let hot = st.data_map.get::<CursorImageSurfaceData>().map(|d| d.lock().map(|a| a.hotspot).unwrap_or_default());
            Some((seen, hot?))
        })?;
        let found = match seen {
            Some((c, found)) if c == commit => found,
            _ => {
                let found = self.read(&buffer);
                with_states(s, |st| {
                    if let Some(seen) = st.data_map.get::<Seen>() {
                        *seen.borrow_mut() = Some((commit, found));
                    }
                });
                found
            }
        };
        let (frame, (w, h)) = found?;
        // The whole buffer is shown (no viewport source, or one that is the
        // whole of it), at the drawing's size in points.
        let whole = view.src.loc.x == 0.0 && view.src.loc.y == 0.0 && view.src.size == size.to_f64();
        let bx = crate::cursor::look(frame.kind).size;
        if !whole || (view.dst.w, view.dst.h) != (bx.0 as i32, bx.1 as i32) {
            tracing::debug!(target: "rouge_compositor::cursor_recognize", "a {w}x{h} picture of {} shown at {}x{} points (its box is {}x{}): drawn as sent", frame.kind, view.dst.w, view.dst.h, bx.0, bx.1);
            return None;
        }
        // Its hot spot within a point of the frame's (in points).
        let hx = frame.hot.0 as f64 * bx.0 as f64 / w as f64;
        let hy = frame.hot.1 as f64 * bx.1 as f64 / h as f64;
        if (hotspot.x as f64 - hx).abs() > 1.0 || (hotspot.y as f64 - hy).abs() > 1.0 {
            tracing::debug!(target: "rouge_compositor::cursor_recognize", "a {w}x{h} picture of {} with its hot spot at {},{} (the frame's is {hx:.1},{hy:.1}): drawn as sent", frame.kind, hotspot.x, hotspot.y);
            return None;
        }
        Some(frame.kind)
    }

    /// The frame `buffer` holds, and its size in pixels: a wl_shm ARGB8888
    /// buffer of one of the theme's sizes, copied (each row, inside
    /// Smithay's guarded access) and hashed.
    fn read(&self, buffer: &smithay::reexports::wayland_server::protocol::wl_buffer::WlBuffer) -> Option<(Frame, (u32, u32))> {
        let mut scratch = self.scratch.borrow_mut();
        let dst: &mut [u8] = &mut scratch;
        let r = with_buffer_contents(buffer, |ptr, len, d| -> Result<(u32, u32), &'static str> {
            if d.format != wl_shm::Format::Argb8888 {
                return Err("not argb8888");
            }
            let (Ok(w), Ok(h)) = (u32::try_from(d.width), u32::try_from(d.height)) else { return Err("a negative size") };
            if !self.sizes.contains(&(w, h)) {
                return Err("not a size of the theme's");
            }
            let (kw, kh) = (w as usize, h as usize);
            let row = kw * 4;
            if dst.len() < row * kh {
                return Err("larger than the theme's largest");
            }
            let (Ok(stride), Ok(offset)) = (usize::try_from(d.stride), usize::try_from(d.offset)) else { return Err("a negative stride or offset") };
            if stride < row {
                return Err("a stride shorter than a row");
            }
            let end = stride.checked_mul(kh - 1).and_then(|v| v.checked_add(row)).and_then(|v| v.checked_add(offset));
            if end.is_none_or(|e| e > len) {
                return Err("the buffer runs past its pool");
            }
            crate::painter::pool_read(&mut *dst, |dst| {
                let out = dst.as_mut_ptr();
                for y in 0..kh {
                    // SAFETY: offset + stride * y + row <= len (checked
                    // above), the pool maps len bytes (Smithay maps zeroes
                    // over a part the client cut away), and dst holds at
                    // least kh rows of `row` bytes (checked above).
                    unsafe { std::ptr::copy_nonoverlapping(ptr.add(offset + stride * y), out.add(y * row), row) };
                }
            });
            Ok((w, h))
        });
        let (w, h) = match r {
            Ok(Ok(wh)) => wh,
            Ok(Err(why)) => {
                tracing::debug!(target: "rouge_compositor::cursor_recognize", "a cursor picture: {why}: drawn as sent");
                return None;
            }
            Err(e) => {
                tracing::debug!(target: "rouge_compositor::cursor_recognize", "a cursor picture not read ({e:?}): drawn as sent");
                return None;
            }
        };
        let n = w as usize * h as usize * 4;
        let key = (w, h, self.keys.hash_one(&dst[..n]));
        match self.frames.get(&key) {
            Some(f) => {
                tracing::debug!(target: "rouge_compositor::cursor_recognize", "a {w}x{h} picture: {} from the theme", f.kind);
                Some((*f, (w, h)))
            }
            None => {
                tracing::debug!(target: "rouge_compositor::cursor_recognize", "a {w}x{h} picture not from the theme: drawn as sent");
                None
            }
        }
    }
}

/// The images of an Xcursor file: each one's size, hot spot and pixels
/// (premultiplied ARGB, one little-endian word a pixel, which is wl_shm
/// ARGB8888's layout too).
/// An image of a file: its width, height, hot spot and pixels.
type Image<'a> = (u32, u32, (u32, u32), &'a [u8]);

fn images(d: &[u8]) -> Result<Vec<Image<'_>>, String> {
    let u = |at: usize| -> Result<u32, String> { d.get(at..at + 4).map(|b| u32::from_le_bytes([b[0], b[1], b[2], b[3]])).ok_or_else(|| "cut short".to_string()) };
    if d.get(0..4) != Some(b"Xcur") {
        return Err("not an Xcursor file".into());
    }
    let header = u(4)? as usize;
    let n = u(12)?;
    if n > IMAGES_MAX {
        return Err(format!("{n} entries"));
    }
    let mut out = Vec::new();
    for k in 0..n as usize {
        let at = header + k * 12;
        if u(at)? != XCUR_IMAGE {
            continue;
        }
        let pos = u(at + 8)? as usize;
        if u(pos)? != 36 || u(pos + 4)? != XCUR_IMAGE {
            return Err("an image with a bad header".into());
        }
        let (w, h) = (u(pos + 16)?, u(pos + 20)?);
        let hot = (u(pos + 24)?, u(pos + 28)?);
        if w == 0 || h == 0 || w > SIDE_MAX || h > SIDE_MAX || hot.0 >= w || hot.1 >= h {
            return Err(format!("an image of {w}x{h} with its hot spot at {},{}", hot.0, hot.1));
        }
        let px = d.get(pos + 36..pos + 36 + (w * h * 4) as usize).ok_or("an image cut short")?;
        out.push((w, h, hot, px));
    }
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A file of one image, as the theme's tool writes it.
    fn file(w: u32, h: u32, hot: (u32, u32), px: &[u8]) -> Vec<u8> {
        let mut d = Vec::new();
        for v in [u32::from_le_bytes(*b"Xcur"), 16, 0x10000, 1, XCUR_IMAGE, 24, 28, 36, XCUR_IMAGE, 24, 1, w, h, hot.0, hot.1, 0] {
            d.extend_from_slice(&v.to_le_bytes());
        }
        d.extend_from_slice(px);
        d
    }

    #[test]
    fn reads_and_bounds() {
        let px = vec![7u8; 24 * 24 * 4];
        let f = file(24, 24, (3, 4), &px);
        let got = images(&f).unwrap();
        assert_eq!(got.len(), 1);
        assert_eq!((got[0].0, got[0].1, got[0].2), (24, 24, (3, 4)));
        // Cut short, a hot spot outside, too large, not a file.
        assert!(images(&f[..f.len() - 1]).is_err());
        assert!(images(&file(24, 24, (24, 0), &px)).is_err());
        assert!(images(&file(300, 1, (0, 0), &vec![0; 1200])).is_err());
        assert!(images(b"Xcuz").is_err());
    }

    #[test]
    fn the_theme_in_the_repository() {
        // Every one of our cursors is in the committed theme, at the four
        // sizes, and no two kinds share a frame.
        let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("../cursor-theme/rouge");
        let p = Pictures::load(&dir);
        let kinds: HashSet<_> = p.frames.values().map(|f| f.kind).collect();
        assert_eq!(kinds.len(), crate::cursor::SET.len());
        for (kind, (bw, bh)) in crate::cursor::SET {
            for n in [24, 36, 48, 72] {
                let (w, h) = (bw * n / 24, bh * n / 24);
                assert!(p.frames.iter().any(|((fw, fh, _), f)| f.kind == kind && (*fw, *fh) == (w, h)), "{kind} at {n}: no {w}x{h} frame");
            }
        }
        assert_eq!(p.scratch.borrow().len(), 84 * 120 * 4);
    }
}
