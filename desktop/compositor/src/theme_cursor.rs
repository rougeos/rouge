//! Our cursors from the theme on the image (T2741): what the compositor
//! draws while the painter has no picture of one to give (no painter, as on
//! the sign-in screen and in setup; a painter that died; a picture still
//! asked). They are the drawings the painter paints (desktop/cursor-theme).
//!
//! The folder is the one given at start (`--cursor-theme`), never one named
//! by the environment or found in a person's folders. A cursor's file is read
//! when it is first needed, and only the size wanted is kept: nothing at
//! start, and a few pictures' worth of memory. The files' bounds are
//! recognize.rs's (a plain file, its size, each picture's size, their count);
//! a file that cannot be read gives no picture, said once in the log, and the
//! built-in arrow is drawn (cursor.rs).

use std::{collections::HashMap, path::PathBuf, rc::Rc};

use smithay::backend::{allocator::Fourcc, renderer::element::memory::MemoryRenderBuffer};
use smithay::utils::Transform;

use crate::recognize::{Image, images, read_file};

/// At most this many pictures of one cursor are kept (ours turn in 16).
const FRAMES_MAX: usize = 64;

/// One picture: its buffer, its size and hot spot in its own pixels, and
/// how long it is shown (ms).
pub struct Frame {
    pub buf: MemoryRenderBuffer,
    pub size: (i32, i32),
    pub hot: (i32, i32),
    delay: u64,
}

/// A cursor at one size: one picture, or those of a turn.
pub struct Cursor {
    frames: Vec<Frame>,
    turn: u64,
}

impl Cursor {
    /// True if it has more than one picture to show in turn.
    pub fn turns(&self) -> bool {
        self.frames.len() > 1 && self.turn > 0
    }

    /// The picture shown `ms` after a turn began (the first when nothing turns).
    pub fn at(&self, ms: u64) -> &Frame {
        if !self.turns() {
            return &self.frames[0];
        }
        let mut left = ms % self.turn;
        for f in &self.frames {
            if left < f.delay {
                return f;
            }
            left -= f.delay;
        }
        &self.frames[0]
    }
}

/// The theme, and what has been read of it: by cursor and wanted size, None
/// for one that could not be.
#[derive(Default)]
pub struct Theme {
    dir: Option<PathBuf>,
    read: HashMap<(&'static str, u32), Option<Rc<Cursor>>>,
}

impl Theme {
    pub fn new(dir: Option<PathBuf>) -> Self {
        Theme { dir, read: HashMap::new() }
    }

    /// Our cursor `name` for an output at `scale`: the pictures of the
    /// smallest size the theme has that is large enough (the largest if none
    /// is), drawn at the cursor's size in points.
    pub fn cursor(&mut self, name: &'static str, scale: f64) -> Option<Rc<Cursor>> {
        let dir = self.dir.as_ref()?;
        // A cursor's size at scale 1 is 24 (the theme's `nominal`).
        let want = (24.0 * scale).round().clamp(1.0, 1024.0) as u32;
        self.read
            .entry((name, want))
            .or_insert_with(|| {
                let path = dir.join("cursors").join(name);
                match load(&path, want) {
                    Ok(c) => Some(Rc::new(c)),
                    Err(e) => {
                        tracing::warn!("cursor theme: {}: {e}: the built-in arrow is drawn for it", path.display());
                        None
                    }
                }
            })
            .clone()
    }
}

fn load(path: &std::path::Path, want: u32) -> Result<Cursor, String> {
    let data = read_file(path)?;
    let list = images(&data)?;
    let nominal = list
        .iter()
        .map(|i| i.nominal)
        .filter(|n| *n >= want)
        .min()
        .or_else(|| list.iter().map(|i| i.nominal).max())
        .ok_or("no picture in it")?;
    let frames: Vec<Frame> = list
        .iter()
        .filter(|i| i.nominal == nominal)
        .take(FRAMES_MAX)
        .map(|&Image { w, h, hot, px, delay, .. }| Frame {
            // (The file's pixels are ARGB8888's bytes, premultiplied.)
            buf: MemoryRenderBuffer::from_slice(px, Fourcc::Argb8888, (w as i32, h as i32), 1, Transform::Normal, None),
            size: (w as i32, h as i32),
            hot: (hot.0 as i32, hot.1 as i32),
            delay: u64::from(delay),
        })
        .collect();
    let turn = frames.iter().map(|f| f.delay).sum();
    Ok(Cursor { frames, turn })
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::Path;

    fn ours() -> Theme {
        Theme::new(Some(Path::new(env!("CARGO_MANIFEST_DIR")).join("../cursor-theme/rouge")))
    }

    #[test]
    fn a_size_for_each_scale() {
        let mut t = ours();
        // The exact size where the theme has it, the next one up between, the largest past it.
        for (scale, px) in [(1.0, 24), (1.25, 36), (1.5, 36), (1.75, 48), (2.0, 48), (3.0, 72), (4.0, 72)] {
            let c = t.cursor("default", scale).expect("our arrow");
            assert_eq!(c.at(0).size, (px, px), "at {scale}");
            assert!(!c.turns());
        }
        for (name, _) in crate::cursor::SET {
            assert!(t.cursor(name, 2.0).is_some(), "{name}");
        }
    }

    #[test]
    fn the_busy_cursors_turn() {
        let c = ours().cursor("wait", 2.0).expect("our wait");
        assert!(c.turns());
        assert_eq!((c.frames.len(), c.turn), (16, 960));
        assert!(std::ptr::eq(c.at(0), c.at(960)) && !std::ptr::eq(c.at(0), c.at(60)));
    }

    #[test]
    fn no_folder_or_a_broken_file() {
        assert!(Theme::new(None).cursor("default", 1.0).is_none());
        let dir = std::env::temp_dir().join(format!("rouge-theme-cursor-{}", std::process::id()));
        std::fs::create_dir_all(dir.join("cursors")).unwrap();
        std::fs::write(dir.join("cursors/default"), b"Xcur and no more").unwrap();
        let mut t = Theme::new(Some(dir.clone()));
        assert!(t.cursor("default", 1.0).is_none());
        assert!(t.cursor("text", 1.0).is_none());
        let _ = std::fs::remove_dir_all(dir);
    }
}
