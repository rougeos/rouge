//! The interface font's files for one script each (`kit_core::backend::Fonts::scripts`; Rouge
//! System's Thai and Korean, D232): drawn after the interface font's own files, which keep their
//! Latin and their digits in such a text, and before the system's fonts.
//!
//! A file is not opened until a text to draw holds one of its script's letters. The look is where
//! a text becomes an element ([`prepare`]), before it is laid out, so the first frame that shows
//! the script already has its font (D70). The file is then mapped, not copied: its pages are the
//! system's, shared by every app that draws the script.

use std::cell::Cell;
use std::fs::File;
use std::io;
use std::ops::RangeInclusive;
use std::os::fd::AsRawFd;
use std::sync::OnceLock;

/// The scripts a file may be given for: the ISO 15924 tag, and the characters that ask for it.
#[allow(clippy::single_range_in_vec_init, reason = "a script's ranges, of which it may have one: not the characters in it")]
static SCRIPTS: [(&[u8; 4], &[RangeInclusive<char>]); 2] = [
    (b"Thai", &['\u{0E00}'..='\u{0E7F}']),
    // Jamo, compatibility jamo, the two extensions of jamo, and the syllables.
    (b"Hang", &['\u{1100}'..='\u{11FF}', '\u{3130}'..='\u{318F}', '\u{A960}'..='\u{A97F}', '\u{AC00}'..='\u{D7FB}']),
];

struct ScriptFont {
    tag: &'static [u8; 4],
    letters: &'static [RangeInclusive<char>],
    file: String,
    /// The family the file declares, read with its first text. None: it could not be read.
    family: OnceLock<Option<String>>,
}

static FONTS: OnceLock<Vec<ScriptFont>> = OnceLock::new();

thread_local! {
    /// The fonts of [`FONTS`] this thread's texts have asked for, one bit each: the renderer keeps
    /// a script's font by thread, and pictures are drawn on one of their own.
    static ASKED: Cell<u32> = const { Cell::new(0) };
}

/// Takes the files, `(tag, path)`, without opening them. Once, before the window opens.
pub fn set(files: &[(String, String)]) {
    let fonts = files.iter().filter_map(|(tag, file)| {
        let known = SCRIPTS.iter().find(|(t, _)| t.as_slice() == tag.as_bytes());
        if known.is_none() {
            eprintln!("kit: script font {file}: no script {tag:?} here (Thai, Hang)");
        }
        known.map(|&(tag, letters)| ScriptFont { tag, letters, file: file.clone(), family: OnceLock::new() })
    });
    let _ = FONTS.set(fonts.collect());
}

/// Before `text` is laid out on this thread: readies the font of each script in it.
pub fn prepare(text: &str) {
    if text.is_ascii() {
        return;
    }
    let Some(fonts) = FONTS.get() else { return };
    let asked = ASKED.get();
    let mut now = asked;
    for (i, font) in fonts.iter().enumerate() {
        if now & (1 << i) == 0 && text.chars().any(|c| font.letters.iter().any(|r| r.contains(&c))) {
            now |= 1 << i;
        }
    }
    if now == asked {
        return;
    }
    ASKED.set(now);
    let ready = fonts.iter().enumerate().filter(|(i, _)| now & (1 << i) != 0);
    rune::text::set_script_fonts(ready.filter_map(|(_, f)| Some((f.tag, f.family()?))));
    // Asked anything while a view is built, the window's text system takes up new files and new
    // scripts together. Left to its layout, it knows the script's font by name at once but its file
    // only from the next frame: the first line would look for a font of the system's, and open its
    // fonts of Han characters, 38.6 MB, to draw nothing with them (T857).
    let _ = rune::text::metrics_stamp();
}

impl ScriptFont {
    fn family(&self) -> Option<&str> {
        let read = || match map(&self.file) {
            Ok(bytes) => {
                let family = rune::text::add_static_font(bytes).into_iter().next();
                if family.is_none() {
                    eprintln!("kit: script font {}: not a font the renderer can read", self.file);
                }
                family
            }
            Err(e) => {
                eprintln!("kit: script font {}: {e}", self.file);
                None
            }
        };
        self.family.get_or_init(read).as_deref()
    }
}

/// The file's bytes, mapped for as long as the process lives.
fn map(path: &str) -> io::Result<&'static [u8]> {
    let file = File::open(path)?;
    let len = file.metadata()?.len() as usize;
    // SAFETY: a new private, read-only mapping of a file that is open here, never unmapped. The
    // files are the system's or a checkout's, replaced whole and never written in place.
    unsafe {
        let at = libc::mmap(std::ptr::null_mut(), len, libc::PROT_READ, libc::MAP_PRIVATE, file.as_raw_fd(), 0);
        if at == libc::MAP_FAILED {
            return Err(io::Error::last_os_error());
        }
        Ok(std::slice::from_raw_parts(at.cast::<u8>(), len))
    }
}
