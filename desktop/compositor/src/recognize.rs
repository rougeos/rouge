//! Pictures of our own cursors (T106, D218). A program that sends its
//! cursor as pixels from our cursor theme (desktop/cursor-theme: X11
//! programs, older toolkits) gets the vector cursor of that kind, drawn at
//! the output's scale, as if it had named the shape through cursor-shape.
//!
//! The theme's files are read once at start, from the folder the
//! compositor is given (`--cursor-theme DIR`); each frame is hashed (64-bit
//! SipHash, keyed at random for this process) and kept by its size in
//! pixels. A client's cursor is recognized when it is one surface with no
//! subsurfaces and a wl_shm ARGB8888 buffer of one of those sizes, not
//! turned (transform normal), whose pixels hash to a frame of that size;
//! its size in points is the drawing's box; and its hot spot is within a
//! point of the frame's. Anything else is drawn as the client sent it.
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

/// What a surface's buffer was found to be at a commit, kept on the surface
/// so that its pixels are read once a commit; and what was last said of it
/// (its box in points and its hot spot), so that a line is written when
/// that changes, not every frame.
#[derive(Clone, Copy, Default)]
struct Seen {
    commit: Option<CommitCounter>,
    found: Option<(Frame, (u32, u32))>,
    said: Option<((i32, i32), (i32, i32))>,
}
type SeenCell = RefCell<Seen>;

/// The log's target for what recognition decides.
const LOG: &str = "rouge_compositor::cursor_recognize";
/// With the cursor debug switch on (cursor.rs), misses are written at info,
/// each distinct one once; past this many, at debug only.
const SAID_MAX: usize = 256;

/// The theme's frames, and the copy a client's buffer is read into.
pub struct Pictures {
    keys: RandomState,
    sizes: HashSet<(u32, u32)>,
    frames: HashMap<(u32, u32, u64), Frame>,
    /// As large as the largest frame, made once at start: a client's buffer
    /// is copied here (after its size is found among the theme's) and
    /// hashed from here.
    scratch: RefCell<Vec<u8>>,
    /// The misses said at info (the debug switch on), each once.
    said: RefCell<HashSet<(String, Option<u64>)>>,
}

impl Pictures {
    /// Nothing is recognized.
    pub fn off() -> Self {
        Pictures { keys: RandomState::new(), sizes: HashSet::new(), frames: HashMap::new(), scratch: RefCell::new(Vec::new()), said: RefCell::default() }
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
        // A picture that is a frame of two kinds, or of one kind with two
        // hot spots, is no one's: refused, so that a client sending it is
        // drawn as sent rather than guessed at.
        let mut refused: HashSet<(u32, u32, u64)> = HashSet::new();
        for (kind, _) in crate::cursor::SET {
            let path = dir.join("cursors").join(kind);
            let data = match read_file(&path) {
                Ok(d) => d,
                Err(e) => {
                    tracing::warn!("cursor pictures: {}: {e}: not recognized", path.display());
                    continue;
                }
            };
            match images(&data) {
                Ok(list) => {
                    for Image { w, h, hot, px, .. } in list {
                        largest = largest.max(px.len());
                        let key = (w, h, p.keys.hash_one(px));
                        let frame = Frame { kind, hot };
                        if refused.contains(&key) {
                            continue;
                        }
                        match p.frames.get(&key) {
                            Some(f) if *f != frame => {
                                tracing::warn!(
                                    "cursor pictures: a {w}x{h} frame of {kind} (hot spot {},{}) is also one of {} (hot spot {},{}): neither is recognized",
                                    hot.0,
                                    hot.1,
                                    f.kind,
                                    f.hot.0,
                                    f.hot.1
                                );
                                p.frames.remove(&key);
                                refused.insert(key);
                            }
                            Some(_) => {}
                            None => {
                                p.frames.insert(key, frame);
                            }
                        }
                    }
                }
                Err(e) => tracing::warn!("cursor pictures: {}: {e}", path.display()),
            }
        }
        // The sizes of the frames kept: a buffer of another size is never
        // read.
        p.sizes = p.frames.keys().map(|&(w, h, _)| (w, h)).collect();
        p.scratch = RefCell::new(vec![0; largest]);
        p
    }

    /// The kind of ours that the client's cursor surface `s` shows, if it is
    /// a picture from the theme (the module's rules); None to draw it as
    /// sent. Its pixels are read once a commit. `loud`: the cursor debug
    /// switch is on, and a miss is said at info, each distinct one once.
    pub fn recognize(&self, s: &WlSurface, loud: bool) -> Option<&'static str> {
        if self.frames.is_empty() {
            if loud {
                self.say(true, None, format_args!("a cursor picture: recognition is off or read no theme: drawn as sent"));
            }
            return None;
        }
        if !s.is_alive() {
            return None;
        }
        let (commit, size, view, transform) = with_renderer_surface_state(s, |r| (r.current_commit(), r.buffer_size(), r.view(), r.buffer_transform()))?;
        let (Some(size), Some(view)) = (size, view) else { return None };
        // The hot spot as set; a poisoned lock is no hot spot (nothing
        // recognized), never (0, 0).
        let (seen, hotspot) = with_states(s, |st| {
            st.data_map.insert_if_missing(SeenCell::default);
            let seen = *st.data_map.get::<SeenCell>()?.borrow();
            let hot = st.data_map.get::<CursorImageSurfaceData>()?.lock().ok()?.hotspot;
            Some((seen, hot))
        })?;
        let now = ((view.dst.w, view.dst.h), (hotspot.x, hotspot.y));
        // A line is written on a new commit, or when the box or the hot
        // spot changed: not every frame.
        let fresh = seen.commit != Some(commit) || seen.said != Some(now);
        let keep = |found| {
            with_states(s, |st| {
                if let Some(c) = st.data_map.get::<SeenCell>() {
                    *c.borrow_mut() = Seen { commit: Some(commit), found, said: Some(now) };
                }
            })
        };
        if !get_children(s).is_empty() {
            if fresh {
                self.say(loud, None, format_args!("a cursor of more than one surface: drawn as sent"));
            }
            keep(seen.found.filter(|_| seen.commit == Some(commit)));
            return None;
        }
        if transform != Transform::Normal {
            if fresh {
                self.say(loud, None, format_args!("a cursor picture with its buffer turned ({transform:?}): drawn as sent"));
            }
            keep(seen.found.filter(|_| seen.commit == Some(commit)));
            return None;
        }
        // The buffer is needed only to read it, once a commit.
        let found = if seen.commit == Some(commit) {
            seen.found
        } else {
            let buffer = with_renderer_surface_state(s, |r| r.buffer().cloned()).flatten()?;
            self.read(&buffer, loud)
        };
        keep(found);
        let (frame, (w, h)) = found?;
        // The whole buffer is shown (no viewport source, or one that is the
        // whole of it), at the drawing's size in points.
        let whole = view.src.loc.x == 0.0 && view.src.loc.y == 0.0 && view.src.size == size.to_f64();
        let bx = crate::cursor::look(frame.kind).size;
        if !whole || (view.dst.w, view.dst.h) != (bx.0 as i32, bx.1 as i32) {
            if fresh {
                self.say(loud, None, format_args!("a {w}x{h} picture of {} shown at {}x{} points (its box is {}x{}): drawn as sent", frame.kind, view.dst.w, view.dst.h, bx.0, bx.1));
            }
            return None;
        }
        // Its hot spot within a point of the frame's (in points).
        let hx = frame.hot.0 as f64 * bx.0 as f64 / w as f64;
        let hy = frame.hot.1 as f64 * bx.1 as f64 / h as f64;
        if (hotspot.x as f64 - hx).abs() > 1.0 || (hotspot.y as f64 - hy).abs() > 1.0 {
            if fresh {
                self.say(loud, None, format_args!("a {w}x{h} picture of {} with its hot spot at {},{} (the frame's is {hx:.1},{hy:.1}): drawn as sent", frame.kind, hotspot.x, hotspot.y));
            }
            return None;
        }
        Some(frame.kind)
    }

    /// A miss: at debug; with the debug switch on (`loud`), at info, each
    /// distinct line (and picture) once, at most `SAID_MAX` of them.
    fn say(&self, loud: bool, picture: Option<u64>, msg: std::fmt::Arguments<'_>) {
        if loud {
            let text = msg.to_string();
            let mut said = self.said.borrow_mut();
            if said.len() < SAID_MAX {
                if said.insert((text.clone(), picture)) {
                    tracing::info!(target: LOG, "{text}");
                    if said.len() == SAID_MAX {
                        tracing::info!(target: LOG, "a cursor picture: {SAID_MAX} misses said; the next ones are written at debug only");
                    }
                }
                return;
            }
        }
        tracing::debug!(target: LOG, "{msg}");
    }

    /// The frame `buffer` holds, and its size in pixels: a wl_shm ARGB8888
    /// buffer of one of the theme's sizes, copied (each row, inside
    /// Smithay's guarded access) and hashed.
    fn read(&self, buffer: &smithay::reexports::wayland_server::protocol::wl_buffer::WlBuffer, loud: bool) -> Option<(Frame, (u32, u32))> {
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
                self.say(loud, None, format_args!("a cursor picture: {why}: drawn as sent"));
                return None;
            }
            Err(e) => {
                self.say(loud, None, format_args!("a cursor picture not read ({e:?}): drawn as sent"));
                return None;
            }
        };
        let n = w as usize * h as usize * 4;
        let key = (w, h, self.keys.hash_one(&dst[..n]));
        match self.frames.get(&key) {
            Some(f) => {
                tracing::debug!(target: LOG, "a {w}x{h} picture: {} from the theme", f.kind);
                Some((*f, (w, h)))
            }
            None => {
                self.say(loud, Some(key.2), format_args!("a {w}x{h} picture not from the theme: drawn as sent"));
                None
            }
        }
    }
}

/// A theme file's bytes: opened once, without waiting (a FIFO or a device
/// is refused, never read), a plain file only, and at most `FILE_MAX`
/// bytes, counted as read (a file that grows is cut, not trusted).
pub(crate) fn read_file(path: &Path) -> Result<Vec<u8>, String> {
    use std::{io::Read, os::unix::fs::OpenOptionsExt};
    let f = std::fs::OpenOptions::new().read(true).custom_flags(libc::O_NONBLOCK | libc::O_NOCTTY).open(path).map_err(|e| e.to_string())?;
    if !f.metadata().map_err(|e| e.to_string())?.is_file() {
        return Err("not a plain file".into());
    }
    let mut d = Vec::new();
    f.take(FILE_MAX + 1).read_to_end(&mut d).map_err(|e| e.to_string())?;
    if d.len() as u64 > FILE_MAX {
        return Err(format!("over {FILE_MAX} bytes"));
    }
    Ok(d)
}

/// An image of a file: its size and hot spot in pixels, its pixels, the
/// size it is for (`nominal`) and how long an animation shows it (ms).
pub(crate) struct Image<'a> {
    pub(crate) w: u32,
    pub(crate) h: u32,
    pub(crate) hot: (u32, u32),
    pub(crate) px: &'a [u8],
    pub(crate) nominal: u32,
    pub(crate) delay: u32,
}

/// The images of an Xcursor file: each one's size, hot spot and pixels
/// (premultiplied ARGB, one little-endian word a pixel, which is wl_shm
/// ARGB8888's layout too). Every offset is checked; and the images of a
/// file do not share bytes, so together they are never more than the file
/// (a table of many entries over one image is refused, not hashed again
/// and again).
pub(crate) fn images(d: &[u8]) -> Result<Vec<Image<'_>>, String> {
    let u = |at: Option<usize>| -> Result<u32, String> {
        at.and_then(|a| d.get(a..a.checked_add(4)?)).map(|b| u32::from_le_bytes([b[0], b[1], b[2], b[3]])).ok_or_else(|| "cut short".to_string())
    };
    if d.get(0..4) != Some(b"Xcur") {
        return Err("not an Xcursor file".into());
    }
    let header = u(Some(4))? as usize;
    let n = u(Some(12))?;
    if n > IMAGES_MAX {
        return Err(format!("{n} entries"));
    }
    let mut out = Vec::new();
    let mut total = 0usize;
    for k in 0..n as usize {
        let at = k.checked_mul(12).and_then(|o| header.checked_add(o));
        if u(at)? != XCUR_IMAGE {
            continue;
        }
        let pos = u(at.and_then(|a| a.checked_add(8)))? as usize;
        let field = |i: usize| u(pos.checked_add(i));
        if field(0)? != 36 || field(4)? != XCUR_IMAGE {
            return Err("an image with a bad header".into());
        }
        let (w, h) = (field(16)?, field(20)?);
        let hot = (field(24)?, field(28)?);
        if w == 0 || h == 0 || w > SIDE_MAX || h > SIDE_MAX || hot.0 >= w || hot.1 >= h {
            return Err(format!("an image of {w}x{h} with its hot spot at {},{}", hot.0, hot.1));
        }
        let len = w as usize * h as usize * 4;
        total = total.saturating_add(36 + len);
        if total > d.len() {
            return Err("its images add up to more than the file (entries that share an image)".into());
        }
        let px = pos.checked_add(36).and_then(|a| d.get(a..a.checked_add(len)?)).ok_or("an image cut short")?;
        out.push(Image { w, h, hot, px, nominal: field(8)?, delay: field(32)? });
    }
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A test's image: width, height, hot spot and pixels.
    type Picture<'a> = (u32, u32, (u32, u32), &'a [u8]);

    /// A file of one image, as the theme's tool writes it.
    fn file(w: u32, h: u32, hot: (u32, u32), px: &[u8]) -> Vec<u8> {
        files(&[(w, h, hot, px)])
    }

    /// A file of these images, in this order.
    fn files(list: &[Picture<'_>]) -> Vec<u8> {
        let mut d = Vec::new();
        let n = list.len() as u32;
        for v in [u32::from_le_bytes(*b"Xcur"), 16, 0x10000, n] {
            d.extend_from_slice(&v.to_le_bytes());
        }
        let mut pos = 16 + 12 * n;
        for (w, h, _, _) in list {
            for v in [XCUR_IMAGE, 24, pos] {
                d.extend_from_slice(&v.to_le_bytes());
            }
            pos += 36 + w * h * 4;
        }
        for (w, h, hot, px) in list {
            for v in [36, XCUR_IMAGE, 24, 1, *w, *h, hot.0, hot.1, 0] {
                d.extend_from_slice(&v.to_le_bytes());
            }
            d.extend_from_slice(px);
        }
        d
    }

    /// Each picture of the theme in `dir`, by its size and pixels: the
    /// kinds and hot spots it is a frame of (parsed straight from the
    /// files, before the loader keeps or refuses anything).
    #[allow(clippy::type_complexity)]
    fn owners(dir: &Path) -> HashMap<(u32, u32, Vec<u8>), HashSet<(&'static str, (u32, u32))>> {
        let mut out: HashMap<_, HashSet<_>> = HashMap::new();
        for (kind, _) in crate::cursor::SET {
            let Ok(data) = std::fs::read(dir.join("cursors").join(kind)) else { continue };
            for Image { w, h, hot, px, .. } in images(&data).unwrap() {
                out.entry((w, h, px.to_vec())).or_default().insert((kind, hot));
            }
        }
        out
    }

    /// A theme folder of these files, under the system's temporary folder,
    /// removed when dropped.
    struct Theme(std::path::PathBuf);
    impl Theme {
        fn new(tag: &str, list: &[(&str, Vec<u8>)]) -> Theme {
            let dir = std::env::temp_dir().join(format!("rouge-recognize-{tag}-{}", std::process::id()));
            let _ = std::fs::remove_dir_all(&dir);
            std::fs::create_dir_all(dir.join("cursors")).unwrap();
            for (name, d) in list {
                std::fs::write(dir.join("cursors").join(name), d).unwrap();
            }
            Theme(dir)
        }
    }
    impl Drop for Theme {
        fn drop(&mut self) {
            let _ = std::fs::remove_dir_all(&self.0);
        }
    }

    #[test]
    fn offsets_far_off_and_shared_images() {
        // Outside reading 4: a table at the end of the address space is
        // cut short, never a wrapped offset.
        let px = vec![7u8; 24 * 24 * 4];
        let mut f = file(24, 24, (3, 4), &px);
        f[4..8].copy_from_slice(&0xffff_fffcu32.to_le_bytes());
        assert!(images(&f).is_err());
        let mut f = file(24, 24, (3, 4), &px);
        f[24..28].copy_from_slice(&0xffff_fffcu32.to_le_bytes());
        assert!(images(&f).is_err());
        // Outside reading 5: 1024 entries over one 256x256 image (a file of
        // 268 KB that would have the start hash 268 MB): refused.
        let big = vec![1u8; 256 * 256 * 4];
        let mut d = Vec::new();
        for v in [u32::from_le_bytes(*b"Xcur"), 16, 0x10000, IMAGES_MAX] {
            d.extend_from_slice(&v.to_le_bytes());
        }
        let pos = 16 + 12 * IMAGES_MAX;
        for _ in 0..IMAGES_MAX {
            for v in [XCUR_IMAGE, 24, pos] {
                d.extend_from_slice(&v.to_le_bytes());
            }
        }
        for v in [36, XCUR_IMAGE, 24, 1, 256, 256, 0, 0, 0] {
            d.extend_from_slice(&v.to_le_bytes());
        }
        d.extend_from_slice(&big);
        assert!(images(&d).is_err(), "1024 entries over one image");
    }

    #[test]
    fn a_fifo_in_the_theme() {
        // Outside reading 2: a FIFO named `default` neither holds the start
        // nor stops the others being read.
        let px = vec![5u8; 24 * 24 * 4];
        let t = Theme::new("fifo", &[("text", file(24, 24, (2, 2), &px))]);
        let fifo = std::ffi::CString::new(t.0.join("cursors/default").into_os_string().into_encoded_bytes()).unwrap();
        // SAFETY: a valid C string; mkfifo creates the node.
        assert_eq!(unsafe { libc::mkfifo(fifo.as_ptr(), 0o600) }, 0);
        let dir = t.0.clone();
        let (tx, rx) = std::sync::mpsc::channel();
        std::thread::spawn(move || {
            let p = Pictures::load(&dir);
            let _ = tx.send(p.frames.values().map(|f| f.kind).collect::<Vec<_>>());
        });
        let kinds = rx.recv_timeout(std::time::Duration::from_secs(5)).expect("the load waited on the FIFO");
        assert_eq!(kinds, vec!["text"]);
    }

    #[test]
    fn a_picture_of_two_is_refused() {
        // Review finding 2: one picture with two hot spots in one kind, or
        // in two kinds: neither is kept (drawn as sent), and the owners'
        // count says so. The same picture twice with the same hot spot (a
        // busy cursor's frames that look alike) is kept.
        let a = vec![1u8; 24 * 24 * 4];
        let b = vec![2u8; 24 * 24 * 4];
        let c = vec![3u8; 24 * 24 * 4];
        let t = Theme::new("two", &[
            ("progress", files(&[(24, 24, (1, 1), &a), (24, 24, (5, 5), &a)])),
            ("default", file(24, 24, (2, 2), &b)),
            ("text", file(24, 24, (2, 2), &b)),
            ("wait", files(&[(24, 24, (3, 3), &c), (24, 24, (3, 3), &c)])),
        ]);
        let p = Pictures::load(&t.0);
        let has = |px: &[u8]| p.frames.get(&(24, 24, p.keys.hash_one(px))).copied();
        assert_eq!(has(&a), None, "one kind, two hot spots");
        assert_eq!(has(&b), None, "two kinds");
        assert_eq!(has(&c), Some(Frame { kind: "wait", hot: (3, 3) }), "the same frame twice");
        let o = owners(&t.0);
        assert_eq!(o.values().filter(|k| k.len() > 1).count(), 2);
    }

    #[test]
    fn reads_and_bounds() {
        let px = vec![7u8; 24 * 24 * 4];
        let f = file(24, 24, (3, 4), &px);
        let got = images(&f).unwrap();
        assert_eq!(got.len(), 1);
        assert_eq!((got[0].w, got[0].h, got[0].hot), (24, 24, (3, 4)));
        // Cut short, a hot spot outside, too large, not a file.
        assert!(images(&f[..f.len() - 1]).is_err());
        assert!(images(&file(24, 24, (24, 0), &px)).is_err());
        assert!(images(&file(300, 1, (0, 0), &vec![0; 1200])).is_err());
        assert!(images(b"Xcuz").is_err());
    }

    #[test]
    fn the_theme_in_the_repository() {
        // Every one of our cursors is in the committed theme, at the four
        // sizes; and each picture in its files belongs to one kind with one
        // hot spot (review finding 3: counted on the files as parsed, not on
        // what the loader kept).
        let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("../cursor-theme/rouge");
        let shared: Vec<_> = owners(&dir).into_iter().filter(|(_, k)| k.len() > 1).map(|((w, h, _), k)| (w, h, k)).collect();
        assert!(shared.is_empty(), "pictures of more than one kind or hot spot: {shared:?}");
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
