//! Where the lists are found, and their loading off the asking thread.
//!
//! A language's lists are two files, `LANG.words.gz` and `LANG.never`, in the first folder of
//! [`data_dirs`] that holds the first: the folders of `KIT_AUTOCORRECT_DIR` (separated by `:`),
//! then `/usr/share/rouge-kit/autocorrect`, where the image is to install them. In development
//! `KIT_AUTOCORRECT_DIR` names this crate's `data/` (the launcher is to set it when unset, as it
//! does the fonts, once a field asks for corrections: stage 3).

use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex, OnceLock};

use crate::Words;

/// Where the image installs the lists.
const SYSTEM_DIR: &str = "/usr/share/rouge-kit/autocorrect";

/// The largest words file read (the English one is under 1 MB).
const MAX_FILE_BYTES: u64 = 16 << 20;

/// The folders searched, in order.
pub fn data_dirs() -> Vec<PathBuf> {
    let mut dirs: Vec<PathBuf> = std::env::var_os("KIT_AUTOCORRECT_DIR")
        .map(|v| std::env::split_paths(&v).filter(|p| p.is_absolute()).collect())
        .unwrap_or_default();
    dirs.push(PathBuf::from(SYSTEM_DIR));
    dirs
}

/// Reads one language's lists from the first of `dirs` that holds its words file.
pub fn read(language: &str, dirs: &[PathBuf]) -> Result<Words, String> {
    let dir = dirs
        .iter()
        .find(|d| d.join(format!("{language}.words.gz")).is_file())
        .ok_or_else(|| format!("no {language}.words.gz in {}", dirs.iter().map(|d| d.display().to_string()).collect::<Vec<_>>().join(", ")))?;
    let words = bounded(&dir.join(format!("{language}.words.gz")))?;
    let never = String::from_utf8(bounded(&dir.join(format!("{language}.never")))?).map_err(|_| format!("{language}.never is not UTF-8"))?;
    let words = Words::parse(&words, &never).map_err(|e| format!("{}: {e}", dir.join(format!("{language}.words.gz")).display()))?;
    if words.language() != language {
        return Err(format!("{language}.words.gz holds the lists of {}", words.language()));
    }
    Ok(words)
}

fn bounded(path: &Path) -> Result<Vec<u8>, String> {
    let len = std::fs::metadata(path).map_err(|e| format!("{}: {e}", path.display()))?.len();
    if len > MAX_FILE_BYTES {
        return Err(format!("{}: larger than {MAX_FILE_BYTES} bytes", path.display()));
    }
    std::fs::read(path).map_err(|e| format!("{}: {e}", path.display()))
}

enum Slot {
    Loading,
    Ready(Arc<Words>),
    Missing,
}

/// The languages' lists, each loaded once, on a thread of its own, the first time it is asked
/// for.
pub struct Library {
    dirs: Vec<PathBuf>,
    slots: Mutex<HashMap<String, Slot>>,
}

impl Library {
    /// A library that reads from `dirs`.
    pub fn new(dirs: Vec<PathBuf>) -> Arc<Library> {
        Arc::new(Library { dirs, slots: Mutex::new(HashMap::new()) })
    }

    /// The process's library, reading from [`data_dirs`] as they were when it was first asked
    /// for.
    pub fn global() -> &'static Arc<Library> {
        static GLOBAL: OnceLock<Arc<Library>> = OnceLock::new();
        GLOBAL.get_or_init(|| Library::new(data_dirs()))
    }

    /// The lists of `language` (a tag, `en-US`, or a bare language, `en`: the lists are by
    /// language), or `None` while they load, when there are none, or when they could not be
    /// read (said once on standard error). Never waits for a file: the first ask starts the
    /// loading and answers `None`.
    pub fn words(self: &Arc<Self>, language: &str) -> Option<Arc<Words>> {
        let language = language.split(['-', '_']).next().unwrap_or("").to_ascii_lowercase();
        if language.is_empty() || !language.bytes().all(|b| b.is_ascii_lowercase()) {
            return None;
        }
        let mut slots = self.slots.lock().unwrap_or_else(|e| e.into_inner());
        match slots.get(&language) {
            Some(Slot::Ready(words)) => return Some(Arc::clone(words)),
            Some(Slot::Loading | Slot::Missing) => return None,
            None => {}
        }
        slots.insert(language.clone(), Slot::Loading);
        drop(slots);
        let library = Arc::clone(self);
        let key = language.clone();
        let spawned = std::thread::Builder::new().name("kit-autocorrect-load".into()).spawn(move || {
            let slot = match read(&key, &library.dirs) {
                Ok(words) => Slot::Ready(Arc::new(words)),
                Err(e) => {
                    eprintln!("kit: autocorrect: {e}; no corrections in this language");
                    Slot::Missing
                }
            };
            library.slots.lock().unwrap_or_else(|e| e.into_inner()).insert(key, slot);
        });
        if let Err(e) = spawned {
            eprintln!("kit: autocorrect: could not start the thread that loads the lists: {e}");
            self.slots.lock().unwrap_or_else(|e| e.into_inner()).insert(language, Slot::Missing);
        }
        None
    }
}
